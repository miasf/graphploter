//! 分解の命令の値（文書 37 の LN6）。芯は `fieldnum::decompose` の 1 組だけで、数の種類を変えて同じ手順に通す:
//!
//! | 成分 | 数の種類 | 答え |
//! |---|---|---|
//! | 分数・根号の数 | [`Term`]（厳密値の道と同じもの） | 根号の式のまま |
//! | スライダーが入る | 分数なら [`Term`] で計算し、ほかは小数 | 小数（動かすたびに式の形が変わらないように） |
//! | 座標・媒介変数が入る | [`Both`]（式の木と、決まった点での値を一緒に持つ） | 式。どのベクトルが従属かは、決まった点で決める |
//!
//! 内積は、行列 $G$（$x^*Gy$）か、自分で決めた関数 $H(x,y)$。どちらも表 $G_{ij}=H(e_i,e_j)$ にしてから使う。
//! 関数の並び（$1,t,t^2$）は、互いの内積の表だけを使い、答えは「渡した関数の 1 次結合」の係数

use fieldnum::decompose::{self as core, Fault, Root, Scalar, C};

use crate::exact::term::Term;
use crate::exact::{ball, num, Stop};
use crate::expand::linalg::Mat;
use crate::expand::{Expander, Val};
use crate::functions::Func;
use crate::parser::{BinOp, Expr};

/// 添字つきの命令の、添字を包む節の名前（解析器の `subscripted_command` が作る。`{qr}_(Q)(A)` → `qr(subscript(Q), A)`）
pub(crate) const SUBSCRIPT: &str = "subscript";

/// 点の成分で決めた内積 $H(x,y)=3x_1y_1+x_2y_2$ の表と確かめの値を並べた命令（[`super::notation`] が作る）:
/// `@gramtable(n, H(e_1,e_1), …, H(p,q), …)`
pub(crate) const TABLE: &str = "gramtable";

/// 関数の並びの直交化（[`super::notation`] が作る）:
/// `@gramfunctions(1 か 2, n, 文字, f_1, …, f_n, H(f_1,f_1), H(f_1,f_2), …)`
pub(crate) const FUNCTIONS: &str = "gramfunctions";

/// 1 次結合とみなす、残りの長さの割合（小数のとき。今までの `gramschmidt` と同じ）
const TOL: f64 = 1e-9;
/// 関数の内積（数値の積分）のとき
const LOOSE: f64 = 1e-6;
/// 根号の式の計算に使ってよい仕事の量（超えたら小数で）
const WORK: u64 = 400_000;
/// 座標の入った式の、大きさの上限
const NODES: usize = 60_000;

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Op {
    GramSchmidt,
    Orthogonalize,
    Qr,
    Svd,
    Polar,
    Cholesky,
    Project,
    LeastSquares,
    LowRank,
    Inertia,
}

/// 命令の名前・添字を取るか
pub(crate) const NAMES: &[(&str, Op, bool)] = &[
    ("gramschmidt", Op::GramSchmidt, true),
    ("orthogonalize", Op::Orthogonalize, true),
    ("qr", Op::Qr, true),
    ("svd", Op::Svd, true),
    ("polardec", Op::Polar, true),
    ("chol", Op::Cholesky, false),
    ("proj", Op::Project, true),
    ("lstsq", Op::LeastSquares, false),
    ("lowrank", Op::LowRank, false),
    ("inertia", Op::Inertia, false),
];

/// 引数の頭に添字（内積・部品・落とす先）があるか
pub(crate) fn indexed(args: &[Expr]) -> bool {
    matches!(args.first(), Some(Expr::Op { op, .. }) if op == SUBSCRIPT)
}

impl Op {
    pub(crate) fn of(name: &str) -> Option<Op> {
        NAMES.iter().find(|n| n.0 == name).map(|n| n.1)
    }

    pub(crate) fn name(self) -> &'static str {
        NAMES.iter().find(|n| n.1 == self).map_or("", |n| n.0)
    }

    /// 見せる名前
    pub(crate) fn title(self) -> &'static str {
        match self {
            Op::GramSchmidt => "グラム・シュミットの正規直交化",
            Op::Orthogonalize => "直交化（長さはそのまま）",
            Op::Qr => "QR 分解 A = QR",
            Op::Svd => "特異値分解 A = UΣV*",
            Op::Polar => "極分解 A = QS",
            Op::Cholesky => "コレスキー分解 A = LL*",
            Op::Project => "正射影（直交射影）",
            Op::LeastSquares => "最小二乗解",
            Op::LowRank => "低い階数の近似",
            Op::Inertia => "慣性（正・負・0 の数）",
        }
    }

    /// いくつかの行列に分ける命令の、部品の名前（添字に書ける別の名前も）
    pub(crate) fn parts(self) -> &'static [&'static [&'static str]] {
        match self {
            Op::Qr => &[&["Q"], &["R"]],
            Op::Svd => &[&["U"], &["Sigma", "S", "D"], &["V"]],
            Op::Polar => &[&["Q", "U"], &["S", "P", "H"]],
            _ => &[],
        }
    }
}

/// 数の表（行の順）
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Grid<S> {
    pub rows: usize,
    pub cols: usize,
    pub a: Vec<S>,
}

impl<S: Clone> Grid<S> {
    pub fn map<T>(&self, f: &mut dyn FnMut(&S) -> Option<T>) -> Option<Grid<T>> {
        Some(Grid { rows: self.rows, cols: self.cols, a: self.a.iter().map(f).collect::<Option<_>>()? })
    }
}

/// 読んだ命令。`a` は行列か、列にベクトルを並べたもの
#[derive(Clone, Debug)]
pub(crate) struct Task<S> {
    pub op: Op,
    /// 部品の番号（添字）
    pub part: Option<usize>,
    pub a: Grid<S>,
    /// 内積の表 $G$（無ければふつうの内積）
    pub form: Option<Grid<S>>,
    /// 影を落とすベクトル $u$・最小二乗の右辺 $b$
    pub b: Option<Vec<S>>,
    /// 近似の階数
    pub count: usize,
    /// 関数の並び（`a` は単位行列、`form` が互いの内積の表）
    pub functions: bool,
}

impl<S: Clone> Task<S> {
    pub fn map<T>(&self, f: &mut dyn FnMut(&S) -> Option<T>) -> Option<Task<T>> {
        Some(Task {
            op: self.op,
            part: self.part,
            a: self.a.map(f)?,
            form: match &self.form {
                Some(g) => Some(g.map(f)?),
                None => None,
            },
            b: match &self.b {
                Some(b) => Some(b.iter().map(&mut *f).collect::<Option<_>>()?),
                None => None,
            },
            count: self.count,
            functions: self.functions,
        })
    }
}

/// 失敗の理由の文
pub(crate) fn explain(op: Op, form: bool, fault: &Fault) -> String {
    match (op, fault) {
        (_, Fault::Undecided) => "0 かどうかが決まらない数があって、計算を進められません".into(),
        (Op::Cholesky, Fault::Negative(k)) => format!("正定値でないので、LL* に分けられません（{} 番目の対角が負になる）", k + 1),
        (Op::Cholesky, Fault::Null(k)) => format!("半正定値でないので、LL* に分けられません（{} 番目の対角が 0 なのに、その列が 0 でない）", k + 1),
        (Op::Cholesky | Op::Inertia, Fault::NotHermitian(i, j)) => format!("対称行列（複素数ならエルミート行列）ではありません（({0}, {1}) 成分と ({1}, {0}) 成分が合わない）", i + 1, j + 1),
        (_, Fault::NotHermitian(i, j)) => format!("内積の表が対称ではないので、内積になりません（({0}, {1}) 成分と ({1}, {0}) 成分が合わない）", i + 1, j + 1),
        (_, Fault::Negative(k)) => format!("内積になっていません（{} 本目から作った向きの、自分との内積が負）", k + 1),
        (_, Fault::Null(k)) if form => format!("正定値の内積ではありません（{} 本目から作った 0 でない向きの長さが 0）", k + 1),
        (_, Fault::Null(_)) => "長さが 0 の向きがあって、計算を進められません".into(),
    }
}

/// 芯の手順に通した答え: 部品ごとの表。特異値分解のように、小数の専用の手順が要るものは None
pub(crate) fn run<S: Root>(t: &Task<S>, tol: f64) -> Result<Option<Vec<Grid<S>>>, String> {
    let (m, n) = (t.a.rows, t.a.cols);
    let told = |f: Fault| explain(t.op, t.form.is_some(), &f);
    if let Some(g) = &t.form {
        core::check_hermitian(g.rows, &g.a, 1e-9).map_err(told)?;
    }
    let weighted = t.form.as_ref().map(|g| core::table(&g.a, g.rows));
    let inner = |x: &[S], y: &[S]| weighted.as_ref().map_or_else(|| core::standard(x, y), |f| f(x, y));
    let columns = || core::columns(m, n, &t.a.a);
    let grid = |rows: usize, cols: usize, a: Vec<S>| Grid { rows, cols, a };
    let vector = |a: Vec<S>| Grid { rows: a.len(), cols: 1, a };
    Ok(Some(match t.op {
        Op::GramSchmidt | Op::Orthogonalize | Op::Qr => {
            let o = core::orthogonalize(&columns(), &inner, tol, !t.functions).map_err(told)?;
            if o.w.is_empty() {
                return Err("0 のベクトルだけなので、直交化した向きは残りません".into());
            }
            if o.kept.len() < n {
                let gone: Vec<String> = (0..n).filter(|k| !o.kept.contains(k)).map(|k| (k + 1).to_string()).collect();
                crate::expand::add_note(&format!("{} 本目は前の{}の 1 次結合なので、除きました", gone.join("・"), if t.functions { "関数" } else { "ベクトル" }));
            }
            if t.op == Op::Orthogonalize {
                return Ok(Some(vec![grid(m, o.w.len(), core::from_columns(&o.w, m))]));
            }
            let (q, r) = core::unit_columns(&o, n);
            let q = grid(m, q.len(), core::from_columns(&q, m));
            if t.op == Op::Qr { vec![q, grid(o.w.len(), n, r)] } else { vec![q] }
        }
        Op::Cholesky => vec![grid(n, n, core::cholesky(n, &t.a.a, tol).map_err(told)?)],
        Op::Project => vec![vector(core::project(t.b.as_deref().unwrap_or(&[]), &columns(), &inner, tol).map_err(told)?)],
        Op::LeastSquares => {
            let f = core::least_squares(m, n, &t.a.a, t.form.as_ref().map(|g| g.a.as_slice()), t.b.as_deref().unwrap_or(&[]), tol).map_err(told)?;
            if !f.free.is_empty() {
                crate::expand::add_note("列が 1 次従属なので、最小二乗解は 1 つに決まりません。長さが最小のものを表示しています");
            }
            vec![vector(f.x)]
        }
        Op::Svd | Op::Polar | Op::LowRank | Op::Inertia => return Ok(None),
    }))
}

/// 小数の専用の手順（特異値分解から作るもの）
pub(crate) fn run_decimal(t: &Task<C>) -> Result<Vec<Grid<C>>, String> {
    let (m, n) = (t.a.rows, t.a.cols);
    let grid = |rows: usize, cols: usize, a: Vec<C>| Grid { rows, cols, a };
    if t.op == Op::Inertia {
        core::check_hermitian(n, &t.a.a, TOL).map_err(|f| explain(t.op, false, &f))?;
        let (d, _) = core::hermitian_eigen(n, &t.a.a).ok_or(BAD)?;
        let size = d.iter().fold(0.0f64, |s, v| s.max(v.abs()));
        // 0 に近い固有値は、0 とも正負とも言わない
        if d.iter().any(|v| v.abs() <= TOL * size && size > 0.0) {
            return Err("0 にとても近い固有値があって、正・負・0 のどれかを数値では決められません".into());
        }
        let count = |f: &dyn Fn(f64) -> bool| C(d.iter().filter(|v| f(**v)).count() as f64, 0.0);
        return Ok(vec![grid(3, 1, vec![count(&|v| v > 0.0), count(&|v| v < 0.0), count(&|v| v == 0.0)])]);
    }
    let mut f = core::svd(m, n, &t.a.a).ok_or(BAD)?;
    // どの道でも同じ向きを出すように、V の列の初めの 0 でない成分を正の実数に
    for p in 0..f.s.len() {
        let Some(c) = (0..n).map(|i| f.v[i * n + p]).find(|c| c.0.hypot(c.1) > TOL) else { continue };
        let size = c.0.hypot(c.1);
        let turn = C(c.0 / size, -c.1 / size);
        (0..n).for_each(|i| f.v[i * n + p] = f.v[i * n + p].mul(&turn));
        if f.s[p] > 0.0 {
            (0..m).for_each(|i| f.u[i * m + p] = f.u[i * m + p].mul(&turn));
        }
    }
    Ok(match t.op {
        Op::Svd => {
            let s = (0..m * n).map(|k| if k / n == k % n { C(f.s[k % n], 0.0) } else { C(0.0, 0.0) }).collect();
            vec![grid(m, m, f.u), grid(m, n, s), grid(n, n, f.v)]
        }
        Op::Polar => {
            if m < n {
                return Err(format!("極分解 A = QS は、行の数が列の数以上の行列で使えます（{m}×{n} です。転置してから分けてください）"));
            }
            if f.s.last().is_some_and(|s| *s <= TOL * f.s[0]) {
                crate::expand::add_note("階数が落ちているので、極分解の Q は 1 つに決まりません（そのうちの 1 つを出しています）");
            }
            let (q, s) = core::polar(m, n, &f);
            vec![grid(m, n, q), grid(n, n, s)]
        }
        _ => {
            let k = t.count;
            if k < f.s.len() && k > 0 && (f.s[k - 1] - f.s[k]).abs() <= TOL * f.s[0] && f.s[k] > 0.0 {
                crate::expand::add_note(&format!("{k} 番目と {} 番目の特異値が同じなので、最も近い行列は 1 つに決まりません（そのうちの 1 つを出しています）", k + 1));
            }
            let gap = f.s.get(k).copied().unwrap_or(0.0);
            let rest = f.s.iter().skip(k).fold(0.0f64, |s, v| s.hypot(*v));
            crate::expand::add_note(&format!("階数 {} の行列での、最良の近似。誤差は ‖A − Aₖ‖ = {}（成分の 2 乗の和では {}）", k.min(f.s.len()), crate::equation::format_number(gap), crate::equation::format_number(rest)));
            vec![grid(m, n, core::low_rank(m, n, &f, k))]
        }
    })
}

const BAD: &str = "成分が有限の数になりません";

// ---------------------------------------------------------------------------
// 数の種類
// ---------------------------------------------------------------------------

impl Scalar for Term {
    fn zero() -> Term {
        Term::int(0)
    }
    fn one() -> Term {
        Term::int(1)
    }
    fn add(&self, o: &Term) -> Term {
        crate::exact::term::add(vec![self.clone(), o.clone()])
    }
    fn sub(&self, o: &Term) -> Term {
        crate::exact::term::sub(self.clone(), o.clone())
    }
    fn mul(&self, o: &Term) -> Term {
        crate::exact::term::mul(vec![self.clone(), o.clone()])
    }
    fn div(&self, o: &Term) -> Term {
        crate::exact::term::div(self.clone(), o.clone())
    }
    fn conj(&self) -> Term {
        if self.as_rat().is_some() { self.clone() } else { crate::exact::term::call(Func::Conj, vec![self.clone()]) }
    }
    fn is_zero(&self, _: &Term, _: f64) -> Option<bool> {
        if let Some(q) = self.as_rat() {
            return Some(num::sign(q) == 0);
        }
        ball::is_zero(self, &mut Vec::new())
    }
    fn sign(&self) -> Option<i8> {
        crate::exact::values::real_sign(self).map(|s| s as i8)
    }
}

impl Root for Term {
    fn root(&self) -> Term {
        crate::exact::term::pow(self.clone(), Term::rat(1, 2))
    }
}

/// 式の木と、決まった点での値
#[derive(Clone, Debug)]
struct Both {
    e: Expr,
    v: C,
}

fn both(e: Expr, v: C) -> Both {
    // 数になった所は、木を短く
    Both { e, v }
}

impl Scalar for Both {
    fn zero() -> Both {
        both(Expr::Num(0.0), C(0.0, 0.0))
    }
    fn one() -> Both {
        both(Expr::Num(1.0), C(1.0, 0.0))
    }
    fn add(&self, o: &Both) -> Both {
        both(crate::diff::add(self.e.clone(), o.e.clone()), self.v.add(&o.v))
    }
    fn sub(&self, o: &Both) -> Both {
        both(crate::diff::sub(self.e.clone(), o.e.clone()), self.v.sub(&o.v))
    }
    fn mul(&self, o: &Both) -> Both {
        both(crate::diff::mul(self.e.clone(), o.e.clone()), self.v.mul(&o.v))
    }
    fn div(&self, o: &Both) -> Both {
        both(crate::diff::div(self.e.clone(), o.e.clone()), self.v.div(&o.v))
    }
    fn conj(&self) -> Both {
        // 複素数の成分だけ（実数の座標の式に共役の節を足さない）
        if self.v.1 == 0.0 { self.clone() } else { both(Expr::Call(Func::Conj, vec![self.e.clone()]), self.v.conj()) }
    }
    fn is_zero(&self, size: &Both, tol: f64) -> Option<bool> {
        self.v.is_zero(&size.v, tol)
    }
    fn sign(&self) -> Option<i8> {
        self.v.sign()
    }
}

impl Root for Both {
    fn root(&self) -> Both {
        both(Expr::Call(Func::Sqrt, vec![self.e.clone()]), self.v.root())
    }
}

/// 実数の数の式だけを通す
fn real(t: Term) -> Option<Term> {
    if t.as_rat().is_some() {
        return Some(t);
    }
    (t.is_number() && ball::value(&t, 64).is_ok_and(|b| b.is_real())).then_some(t)
}

// ---------------------------------------------------------------------------
// 根号の式の道（厳密値の道と共通）
// ---------------------------------------------------------------------------

/// 根号の式で計算する。形が大きくて出せないものは [`Stop::NotFound`]
pub(crate) fn run_exact(t: &Task<Term>) -> Result<Vec<Grid<Term>>, Stop> {
    let no = |s: String| Stop::NotFound(s);
    let out = match t.op {
        Op::Inertia => {
            let (_, d) = core::congruence(t.a.cols, &t.a.a).map_err(|f| no(explain(t.op, false, &f)))?;
            let k = core::inertia(&d).map_err(|f| no(explain(t.op, false, &f)))?;
            vec![Grid { rows: 3, cols: 1, a: k.iter().map(|k| Term::int(*k as i64)).collect() }]
        }
        Op::Svd | Op::Polar | Op::LowRank => from_singular(t, &singular(&t.a)?)?,
        _ => run(t, 0.0).map_err(no)?.ok_or_else(|| no("この分解は、まだ厳密に計算できません".into()))?,
    };
    if crate::exact::exhausted() {
        return Err(Stop::TimeUp);
    }
    Ok(out)
}

/// 根号の式の特異値分解: 特異値（大きい順）と、$U$・$V$ の列
struct Singular {
    s: Vec<Term>,
    u: Vec<Vec<Term>>,
    v: Vec<Vec<Term>>,
}

fn times(a: &Grid<Term>, v: &[Term], turned: bool) -> Vec<Term> {
    let (r, c) = if turned { (a.cols, a.rows) } else { (a.rows, a.cols) };
    (0..r).map(|i| crate::exact::term::add((0..c).map(|j| (if turned { &a.a[j * a.cols + i] } else { &a.a[i * a.cols + j] }).mul(&v[j])).collect())).collect()
}

/// 正規直交な並びに、標準の向きを足して `n` 本にする
fn complete(mut q: Vec<Vec<Term>>, n: usize) -> Result<Vec<Vec<Term>>, Stop> {
    let have = q.len();
    if have < n {
        let e = (0..n).map(|k| (0..n).map(|j| Term::int(i64::from(j == k))).collect::<Vec<_>>());
        let all: Vec<Vec<Term>> = q.iter().cloned().chain(e).collect();
        let o = core::orthogonalize(&all, &core::standard, 0.0, true).map_err(|f| Stop::NotFound(explain(Op::Svd, false, &f)))?;
        q.extend(core::unit_columns(&o, all.len()).0.into_iter().skip(have));
    }
    Ok(q)
}

/// 有理数の行列の特異値分解。短い方の辺の $A^{\mathsf T}A$ の固有値が、2 次までの方程式の根のときだけ
fn singular(a: &Grid<Term>) -> Result<Singular, Stop> {
    let flip = a.cols > a.rows;
    let n = a.cols.min(a.rows);
    let line = |k: usize| -> Vec<Term> { (0..a.rows.max(a.cols)).map(|i| if flip { a.a[k * a.cols + i].clone() } else { a.a[i * a.cols + k].clone() }).collect() };
    let lines: Vec<Vec<Term>> = (0..n).map(line).collect();
    let gram: Vec<Term> = (0..n * n).map(|k| core::standard(&lines[k / n], &lines[k % n])).collect();
    let e = crate::exact::eigen::eigen(&crate::exact::matrix::EMat { rows: n, cols: n, a: gram }, n, &crate::exact::Budget::new(WORK))?;
    let mut pairs: Vec<(f64, Term, Vec<Vec<Term>>)> = Vec::new();
    for (root, vectors) in crate::exact::eigen::spaces(&e).ok_or_else(|| Stop::NotFound("特異値が 3 次以上の方程式の根なので、根号の式では出しません".into()))? {
        let o = core::orthogonalize(&vectors, &core::standard, 0.0, true).map_err(|f| Stop::NotFound(explain(Op::Svd, false, &f)))?;
        let v = ball::value(&root, 64).map_err(|_| Stop::NotFound(BAD.into()))?.to_f64().0;
        pairs.push((v, root, core::unit_columns(&o, vectors.len()).0));
    }
    pairs.sort_by(|a, b| b.0.total_cmp(&a.0));
    let (mut s, mut near, mut far) = (Vec::new(), Vec::new(), Vec::new());
    for (_, root, vectors) in pairs {
        let zero = Scalar::is_zero(&root, &root, 0.0).ok_or_else(|| Stop::NotFound(BAD.into()))?;
        let len = root.root();
        for v in vectors {
            if !zero {
                far.push(times(a, &v, flip).iter().map(|c| c.div(&len)).collect());
            }
            s.push(if zero { Term::int(0) } else { len.clone() });
            near.push(v);
        }
    }
    let far = complete(far, a.rows.max(a.cols))?;
    // どの道でも同じ向きを出すように、V の列の初めの 0 でない成分を正に
    let (mut near, mut far) = (near, far);
    // 固有ベクトルが足りない（成分が 10^{308} の行列は、丸めで固有値がつぶれる）
    if near.len() < n || far.len() < n {
        return Err(Stop::NotFound(BAD.into()));
    }
    for p in 0..n {
        let first = (if flip { &far[p] } else { &near[p] }).iter().find_map(|c| c.sign().filter(|s| *s != 0));
        if first == Some(-1) {
            for list in [&mut near, &mut far] {
                list[p] = list[p].iter().map(|c| Term::int(0).sub(c)).collect();
            }
        }
    }
    Ok(if flip { Singular { s, u: near, v: far } } else { Singular { s, u: far, v: near } })
}

fn from_singular(t: &Task<Term>, f: &Singular) -> Result<Vec<Grid<Term>>, Stop> {
    let (m, n) = (t.a.rows, t.a.cols);
    // Σ c_p x_p y_p^T
    let sum = |c: &[Term], x: &[Vec<Term>], y: &[Vec<Term>], rows: usize, cols: usize| Grid {
        rows,
        cols,
        a: (0..rows * cols).map(|k| crate::exact::term::add(c.iter().enumerate().map(|(p, c)| c.mul(&x[p][k / cols]).mul(&y[p][k % cols])).collect())).collect(),
    };
    Ok(match t.op {
        Op::Svd => vec![
            Grid { rows: m, cols: m, a: core::from_columns(&f.u, m) },
            Grid { rows: m, cols: n, a: (0..m * n).map(|k| if k / n == k % n { f.s[k % n].clone() } else { Term::int(0) }).collect() },
            Grid { rows: n, cols: n, a: core::from_columns(&f.v, n) },
        ],
        Op::Polar if m >= n => vec![sum(&vec![Term::int(1); n], &f.u, &f.v, m, n), sum(&f.s, &f.v, &f.v, n, n)],
        Op::LowRank => vec![sum(&f.s[..t.count.min(f.s.len())], &f.u, &f.v, m, n)],
        _ => return Err(Stop::NotFound("極分解 A = QS は、行の数が列の数以上の行列で使えます".into())),
    })
}

// ---------------------------------------------------------------------------
// 引数を読む
// ---------------------------------------------------------------------------

/// 引数の値を読む相手（展開の段と、厳密値の道）
pub(crate) trait Reader {
    type S: Clone;
    /// 行列・ベクトル・数・並び
    fn read(&mut self, e: &Expr) -> Result<Read<Self::S>, String>;
    /// 決めてある 2 変数の関数 `h` の値 $h(x,y)$
    fn pair(&mut self, h: &str, x: Vec<Self::S>, y: Vec<Self::S>) -> Result<Self::S, String>;
    fn number(v: i64) -> Self::S;
    /// 数の値（0 以上の整数の引数）
    fn whole(&mut self, v: &Self::S) -> Option<usize>;
}

pub(crate) enum Read<S> {
    Grid(Grid<S>),
    Scalar(S),
    List(Vec<Read<S>>),
}

/// $H(p,q)$ の値が、表から計算した $p^{\mathsf T}Gq$ と同じか（決められなければ None）
type Same<R> = dyn Fn(&mut R, &<R as Reader>::S, &[<R as Reader>::S], &[i64], &[i64]) -> Option<bool>;

/// 内積の書き方: 行列か、関数の名前
enum Form<S> {
    Table(Grid<S>),
    Name(String),
}

fn form<R: Reader>(r: &mut R, e: &Expr) -> Result<Form<R::S>, String> {
    if let Expr::Var(n) = e {
        if matches!(crate::expand::current_defs().get(n), Some(crate::expand::Def::Function { args, .. }) if args.len() == 2) {
            return Ok(Form::Name(n.clone()));
        }
    }
    match r.read(e)? {
        Read::Grid(g) if g.rows == g.cols => Ok(Form::Table(g)),
        _ => Err("内積は、正方行列 G（x*Gy と読みます）か、2 つのベクトルの関数 H(x, y) にしてください".into()),
    }
}

/// 内積の表 $G_{ij}=H(e_i,e_j)$。2 次の式などを内積と読まないよう、$H$ が両方の引数で 1 次かを確かめる（[`bilinear`]）
fn table<R: Reader>(r: &mut R, f: Form<R::S>, n: usize) -> Result<Grid<R::S>, String> {
    match f {
        Form::Table(g) if g.rows == n => Ok(g),
        Form::Table(g) => Err(format!("内積の行列は {}×{} ですが、ベクトルは {n} 成分です", g.rows, g.cols)),
        Form::Name(h) => {
            let unit = |k: usize| (0..n).map(|j| R::number(i64::from(j == k))).collect::<Vec<_>>();
            let mut a = Vec::with_capacity(n * n);
            for i in 0..n {
                for j in 0..n {
                    a.push(r.pair(&h, unit(i), unit(j)).map_err(|e| format!("内積 {h} を計算できません（{e}）"))?);
                }
            }
            Ok(Grid { rows: n, cols: n, a })
        }
    }
}

/// 1 次かを確かめる、`k` 番目の点の組
pub(super) fn probe(k: i64, n: usize) -> (Vec<i64>, Vec<i64>) {
    let point = |s: i64| (0..n as i64).map(|j| (j * j * (s + 1) + 3 * j + 2 * s + 1) % 7 - 2).collect::<Vec<i64>>();
    (point(k), point(k + 4))
}

/// 確かめる点の組の数
pub(super) const PROBES: i64 = 3;

/// 表と確かめの値を並べた命令 [`TABLE`] の表
pub(crate) fn listed_table<R: Reader>(r: &mut R, args: &[Expr], same: &Same<R>) -> Result<Grid<R::S>, String> {
    let Some(Expr::Num(n)) = args.first() else { return Err("内部エラー: 内積の表".into()) };
    let n = *n as usize;
    let mut v = Vec::with_capacity(args.len());
    for a in &args[1..] {
        match r.read(a).map_err(|e| format!("内積を計算できません（{e}）"))? {
            Read::Scalar(s) => v.push(s),
            _ => return Err("内積の値は、数にしてください".into()),
        }
    }
    let rest = v.split_off(n * n);
    for (k, got) in rest.iter().enumerate() {
        let (x, y) = probe(k as i64, n);
        if same(r, got, &v, &x, &y) == Some(false) {
            return Err("内積ではありません（それぞれの引数について 1 次の式になっていない）".into());
        }
    }
    Ok(Grid { rows: n, cols: n, a: v })
}

/// $H(x,y)=x^{\mathsf T}Gy$ が、決まったいくつかの整数の点で合うか。合わなければ、$H$ は 1 次ではないので内積でない
fn bilinear<R: Reader>(r: &mut R, h: &str, g: &Grid<R::S>, same: &Same<R>) -> Result<(), String> {
    let n = g.rows;
    for k in 0..PROBES {
        let (x, y) = probe(k, n);
        let v = |p: &[i64]| p.iter().map(|c| R::number(*c)).collect::<Vec<_>>();
        let got = r.pair(h, v(&x), v(&y))?;
        if same(r, &got, &g.a, &x, &y) == Some(false) {
            return Err(format!("{h} は内積ではありません（それぞれの引数について 1 次の式になっていない）"));
        }
    }
    Ok(())
}

/// ベクトルの並びを、列に並べる
fn listed<S: Clone>(items: Vec<Read<S>>, what: &str) -> Result<Grid<S>, String> {
    let mut columns: Vec<Vec<S>> = Vec::new();
    for i in items {
        match i {
            Read::Grid(g) if g.rows == 1 || g.cols == 1 => columns.push(g.a),
            Read::List(inner) => {
                let g = listed(inner, what)?;
                columns.extend((0..g.cols).map(|j| (0..g.rows).map(|i| g.a[i * g.cols + j].clone()).collect()));
            }
            _ => return Err(format!("{what} の引数は、ベクトルの並びか行列 1 つにしてください")),
        }
    }
    let n = columns.first().map_or(0, Vec::len);
    if n == 0 {
        return Err(format!("{what} の中に、ベクトルを書いてください"));
    }
    if columns.iter().any(|c| c.len() != n) {
        return Err(format!("{what} のベクトルの成分の数がそろっていません"));
    }
    Ok(Grid { rows: n, cols: columns.len(), a: (0..n).flat_map(|i| columns.iter().map(move |c| c[i].clone())).collect() })
}

fn matrix<R: Reader>(r: &mut R, e: &Expr, what: &str) -> Result<Grid<R::S>, String> {
    match r.read(e)? {
        Read::Grid(g) => Ok(g),
        Read::List(v) => listed(v, what),
        Read::Scalar(v) => Ok(Grid { rows: 1, cols: 1, a: vec![v] }),
    }
}

/// 引数から命令を読む。関数の並びなら、もとの関数も返す
pub(crate) fn task<R: Reader>(
    r: &mut R,
    op: Op,
    args: &[Expr],
    same: &Same<R>,
) -> Result<(Task<R::S>, Vec<R::S>), String> {
    let what = op.name();
    let (sub, args) = match args {
        [Expr::Op { op: o, args: s }, rest @ ..] if o == SUBSCRIPT => (s.first(), rest),
        _ => (None, args),
    };
    let what = if what == "polardec" { "polar" } else { what };
    let mut part = None;
    if let (Some(s), false) = (sub, op.parts().is_empty()) {
        part = match s {
            Expr::Num(k) => (1..=op.parts().len()).position(|p| p as f64 == *k),
            Expr::Var(v) => op.parts().iter().position(|p| p.contains(&v.as_str())),
            _ => None,
        };
        if part.is_none() {
            return Err(format!("{what} の添字は {} のどれかにしてください", op.parts().iter().map(|p| p[0]).collect::<Vec<_>>().join("・")));
        }
    }
    let mut out = Task { op, part, a: Grid { rows: 0, cols: 0, a: Vec::new() }, form: None, b: None, count: 0, functions: false };
    let mut given = None;
    let need = |n: std::ops::RangeInclusive<usize>, how: &str| if n.contains(&args.len()) { Ok(()) } else { Err(format!("{what} は {how} の形で書いてください")) };
    let vector = |r: &mut R, e: &Expr, n: usize, name: &str| -> Result<Vec<R::S>, String> {
        let g = matrix(r, e, what)?;
        if (g.rows == 1 || g.cols == 1) && g.a.len() == n { Ok(g.a) } else { Err(format!("{name}は、{n} 成分のベクトルにしてください")) }
    };
    match op {
        Op::GramSchmidt | Op::Orthogonalize => {
            need(1..=usize::MAX, &format!("{what}(u, v, …) か {what}(A)"))?;
            given = sub;
            let mut items = args.iter().map(|a| r.read(a)).collect::<Result<Vec<_>, _>>()?;
            if let [Read::Grid(_)] = items.as_slice() {
                let Some(Read::Grid(g)) = items.pop() else { unreachable!() };
                out.a = g;
            } else {
                // 1 つの並び [1, x, x²] は、中身を並べたもの
                if matches!(items.as_slice(), [Read::List(_)]) {
                    if let Some(Read::List(v)) = items.pop() {
                        items = v;
                    }
                }
                if items.iter().all(|i| matches!(i, Read::Scalar(_))) {
                    let fs: Vec<R::S> = items.into_iter().filter_map(|i| if let Read::Scalar(s) = i { Some(s) } else { None }).collect();
                    let n = fs.len();
                    out.functions = true;
                    out.a = Grid { rows: n, cols: n, a: (0..n * n).map(|k| R::number(i64::from(k / n == k % n))).collect() };
                    return Ok((out, fs));
                }
                out.a = listed(items, what)?;
            }
        }
        Op::Project => {
            let onto = sub.ok_or("proj は、落とす先を添字に書いてください（proj_v(u)。v はベクトル・列を並べた行列・ベクトルの並び）")?;
            out.a = matrix(r, onto, what)?;
            if out.a.rows == 1 {
                (out.a.rows, out.a.cols) = (out.a.cols, 1);
            }
            let n = out.a.rows;
            // proj_v(2, 0) は、点 (2, 0) の影
            let mut heads = Vec::new();
            for a in args.iter().take(n) {
                match r.read(a) {
                    Ok(Read::Scalar(v)) => heads.push(v),
                    _ => break,
                }
            }
            let used = if n > 1 && heads.len() == n {
                out.b = Some(heads);
                n
            } else {
                out.b = Some(vector(r, args.first().ok_or("proj_V(u) の u を書いてください")?, n, "射影する u ")?);
                1
            };
            if args.len() > used + 1 {
                return Err("proj は proj_V(u)（内積を決めるなら proj_V(u, H)）の形で書いてください".into());
            }
            given = args.get(used);
        }
        Op::LeastSquares => {
            need(2..=3, "lstsq(A, b)（重みを付けるなら lstsq(A, b, W)）")?;
            out.a = matrix(r, &args[0], what)?;
            out.b = Some(vector(r, &args[1], out.a.rows, "右辺 b ")?);
            given = args.get(2);
        }
        Op::LowRank => {
            need(2..=2, "lowrank(A, k)")?;
            out.a = matrix(r, &args[0], what)?;
            let k = match r.read(&args[1])? {
                Read::Scalar(k) => r.whole(&k),
                _ => None,
            };
            out.count = k.ok_or("lowrank(A, k) の k は、0 以上の整数にしてください")?;
        }
        Op::Qr | Op::Svd | Op::Polar | Op::Cholesky | Op::Inertia => {
            need(1..=1, &format!("{what}(A)"))?;
            out.a = matrix(r, &args[0], what)?;
            if matches!(op, Op::Cholesky | Op::Inertia) && out.a.rows != out.a.cols {
                return Err(format!("{}は正方行列で使えます（{}×{} です）", op.title(), out.a.rows, out.a.cols));
            }
        }
    }
    if let Some(e) = given {
        let f = form(r, e)?;
        let name = if let Form::Name(h) = &f { Some(h.clone()) } else { None };
        let g = table(r, f, out.a.rows)?;
        if let Some(h) = name {
            bilinear(r, &h, &g, same)?;
        }
        out.form = Some(g);
    }
    Ok((out, Vec::new()))
}

/// 引数を行列と読む前の、部品を 1 つ選ぶ。選んでいなければ案内する
pub(crate) fn pick<S>(op: Op, part: Option<usize>, mut all: Vec<Grid<S>>) -> Result<Grid<S>, String> {
    if all.len() == 1 {
        return Ok(all.remove(0));
    }
    match part {
        Some(k) => Ok(all.swap_remove(k)),
        None => {
            let names: Vec<&str> = op.parts().iter().map(|p| if p[0] == "Sigma" { "Σ" } else { p[0] }).collect();
            Err(format!(
                "{0} の答えは {1} 個の行列です。({2}) = {0}(A) の行で名前を付けるか、{0}_{3}(A) のように添字で 1 つ選んでください",
                op.name(),
                names.len(),
                names.join(", "),
                names[0]
            ))
        }
    }
}

// ---------------------------------------------------------------------------
// 展開の段
// ---------------------------------------------------------------------------

struct Expanding<'a, 'b>(&'a mut Expander<'b>);

fn read_value(v: Expr) -> Read<Expr> {
    if let Some(m) = Mat::of(&v) {
        // 点の組 ((1,2),(3,4)) は並び
        if m.cols == 1 && m.items.iter().any(|i| Mat::of(i).is_some()) {
            return Read::List(m.items.into_iter().map(read_value).collect());
        }
        return Read::Grid(Grid { rows: m.rows, cols: m.cols, a: m.items });
    }
    match v {
        Expr::List(items, ..) => Read::List(items.into_iter().map(read_value).collect()),
        v => Read::Scalar(v),
    }
}

impl Reader for Expanding<'_, '_> {
    type S = Expr;

    fn read(&mut self, e: &Expr) -> Result<Read<Expr>, String> {
        Ok(read_value(self.0.scalar(e)?))
    }

    fn pair(&mut self, h: &str, x: Vec<Expr>, y: Vec<Expr>) -> Result<Expr, String> {
        let v = |mut a: Vec<Expr>| if a.len() == 1 { a.remove(0) } else { Expr::Tuple(a) };
        self.0.scalar(&Expr::Apply { name: h.into(), primes: 0, args: vec![v(x), v(y)] })
    }

    fn number(v: i64) -> Expr {
        Expr::Num(v as f64)
    }

    fn whole(&mut self, v: &Expr) -> Option<usize> {
        let k = crate::expand::numbers(std::slice::from_ref(v), self.0.params)?[0];
        (k >= 0.0 && k.fract() == 0.0 && k < 1e6).then_some(k as usize)
    }
}

/// 展開した後の成分の、名前（スライダー・座標）
fn names(t: &Task<Expr>) -> Vec<String> {
    let mut out = Vec::new();
    let form = t.form.iter().flat_map(|g| g.a.iter());
    t.a.a.iter().chain(form).chain(t.b.iter().flatten()).for_each(|e| e.collect_vars(&mut out));
    out.sort();
    out.dedup();
    out
}

/// 実数・複素数の式
fn number(c: &C) -> Expr {
    let im = |v: f64| if v == 1.0 { Expr::Const(crate::parser::Constant::I) } else { Expr::Bin(BinOp::Mul, Box::new(Expr::Num(v)), Box::new(Expr::Const(crate::parser::Constant::I))) };
    match (c.0, c.1) {
        (re, 0.0) => Expr::Num(re + 0.0),
        (0.0, v) => im(v),
        (re, v) => Expr::Bin(BinOp::Add, Box::new(Expr::Num(re)), Box::new(im(v))),
    }
}

/// 数の式の値を、式に。根号の式のままにするか（`keep`）、小数にするか
fn engine(t: &Term, keep: bool) -> Option<Expr> {
    if keep || t.as_rat().is_some_and(|q| *q.denominator() == num::Nat::ONE) {
        if let Ok(e) = crate::parser::parse(&crate::exact::latex::to_engine(t)) {
            return Some(match e {
                Expr::Neg(x) if matches!(*x, Expr::Num(_)) => if let Expr::Num(v) = *x { Expr::Num(-v) } else { unreachable!() },
                e => e,
            });
        }
    }
    let v = ball::value(t, 64).ok()?.to_f64();
    (v.0.is_finite() && v.1 == 0.0).then_some(Expr::Num(v.0))
}

/// 数だけの成分を、根号の式に
fn terms(x: &Expander, t: &Task<Expr>, slides: bool) -> Option<Task<Term>> {
    let mut convert = crate::exact::convert::Converter::new(x.defs, x.params);
    t.map(&mut |e| {
        if slides {
            // スライダーの今の値で、分数になるときだけ
            return crate::linalg::Matrix::from_items(1, 1, std::slice::from_ref(e), x.params)?.rationals().map(|q| Term::Num(q[0].0.clone()));
        }
        if written(e) { convert.term(e).ok().and_then(real) } else { None }
    })
}

/// 打った数だけの式か（数値の計算で出た 0.3333333333333333 のような数を、書いたとおりの分数と取り違えない）
pub(crate) fn written(e: &Expr) -> bool {
    let ok = std::cell::Cell::new(true);
    let _ = e.rewrite(&|node| {
        if let Expr::Num(v) = node {
            ok.set(ok.get() && crate::linalg::literal_rat(*v).is_some());
        }
        None
    });
    ok.get()
}

fn decimals(x: &Expander, t: &Task<Expr>) -> Option<Task<C>> {
    t.map(&mut |e| x.constant_value(e).map(|z| C(z.re, z.im)))
}

/// 命令の答え（部品の全部。成分は式）。関数の並びなら、答えの列は係数
pub(crate) fn solve(x: &mut Expander, t: &Task<Expr>) -> Result<Vec<Grid<Expr>>, String> {
    let used = names(t);
    let free: Vec<&String> = used.iter().filter(|n| !x.params.contains_key(*n)).collect();
    if !free.is_empty() {
        return symbolic(x, t, &free);
    }
    let slides = !used.is_empty();
    if slides {
        crate::expand::note_params(&used);
    }
    // 根号の式で（特異値は、スライダーを動かすたびに因数分解しないよう、小数で）
    let singular = matches!(t.op, Op::Svd | Op::Polar | Op::LowRank);
    if !(slides && singular) {
        let (found, _) = crate::exact::with_work_limit(WORK, || terms(x, t, slides).map(|t| run_exact(&t)));
        match found {
            Some(Ok(grids)) => {
                if let Some(out) = grids.iter().map(|g| g.map(&mut |v| engine(v, !slides))).collect::<Option<Vec<_>>>() {
                    if t.op == Op::LowRank {
                        // 誤差の注は、小数の道が付ける
                        let _ = decimals(x, t).map(|t| run_decimal(&t));
                    }
                    return Ok(out);
                }
            }
            // 内積でない・正定値でないなどは、正確に分かった誤り
            Some(Err(Stop::NotFound(why))) if !singular && !why.starts_with("0 かどうか") => return Err(why),
            _ => {}
        }
    }
    let d = decimals(x, t).ok_or(BAD)?;
    let out = match run(&d, if t.functions { LOOSE } else { TOL })? {
        Some(out) => out,
        None => run_decimal(&d)?,
    };
    out.iter().map(|g| g.map(&mut |v| (v.0.is_finite() && v.1.is_finite()).then(|| number(v)))).collect::<Option<Vec<_>>>().ok_or_else(|| BAD.into())
}

/// 座標・媒介変数の入った成分: 式のまま計算する
fn symbolic(x: &Expander, t: &Task<Expr>, free: &[&String]) -> Result<Vec<Grid<Expr>>, String> {
    if matches!(t.op, Op::Svd | Op::Polar | Op::LowRank | Op::Inertia) {
        return Err(format!("{}の行列の成分は、数とスライダーだけで書いてください（{} が入っています）", t.op.title(), free[0]));
    }
    let mut last = BAD.to_string();
    let mut best: Option<Vec<Grid<Both>>> = None;
    // いちばん多く残る点で、どのベクトルが従属かを決める
    for k in 0..4usize {
        let put = |n: &str| free.iter().position(|f| *f == n).map(|i| Expr::Num(0.37 + 1.618 * ((k * 5 + i * 3 + 1) as f64 * 0.754_877_666_2).fract()));
        let at = t.map(&mut |e| x.constant_value(&e.substitute(&put)).map(|z| both(e.clone(), C(z.re, z.im))));
        let Some(at) = at else { continue };
        match run(&at, TOL) {
            Ok(Some(g)) => {
                if best.as_ref().is_none_or(|b| g[0].cols > b[0].cols) {
                    best = Some(g);
                }
            }
            Ok(None) => {}
            Err(why) => last = why,
        }
    }
    let out = best.ok_or(last)?;
    if out.iter().flat_map(|g| &g.a).map(|b| b.e.node_count()).sum::<usize>() > NODES {
        return Err(format!("{}の式が大きくなりすぎます（ベクトルの数を減らすか、成分を数にしてください）", t.op.title()));
    }
    Ok(out.iter().filter_map(|g| g.map(&mut |b| Some(b.e.clone()))).collect())
}

/// 展開の段で命令を読む
pub(crate) fn read(x: &mut Expander, op: Op, args: &[Expr]) -> Result<(Task<Expr>, Vec<Expr>), String> {
    task(&mut Expanding(x), op, args, &same)
}

/// [`TABLE`] の値
pub(crate) fn gram_table(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let g = listed_table(&mut Expanding(x), args, &same)?;
    Ok(Val::S(Mat { rows: g.rows, cols: g.cols, items: g.a }.into_expr()))
}

fn same(r: &mut Expanding<'_, '_>, got: &Expr, g: &[Expr], p: &[i64], q: &[i64]) -> Option<bool> {
    // 差の式を数にして比べる（座標が残っていれば、見ない）
    let v = crate::expand::numbers(&g.iter().chain([got]).cloned().collect::<Vec<_>>(), r.0.params)?;
    let n = p.len();
    let (mut want, mut size) = (0.0, 1.0f64);
    for i in 0..n {
        for j in 0..n {
            let c = v[i * n + j] * (p[i] * q[j]) as f64;
            want += c;
            size += c.abs();
        }
    }
    Some((v[n * n] - want).abs() <= 1e-9 * size)
}

/// 式の中の命令
fn call(x: &mut Expander, op: Op, args: &[Expr]) -> Result<Val, String> {
    let (t, functions) = read(x, op, args)?;
    if t.functions {
        return Err(NO_FORM.into());
    }
    let _ = functions;
    let part = t.part;
    if part.is_none() && op.parts().len() > 1 {
        return pick::<Expr>(op, None, vec![t.a.clone(), t.a]).map(|_| unreachable!());
    }
    let g = pick(op, part, solve(x, &t)?)?;
    Ok(Val::S(Mat { rows: g.rows, cols: g.cols, items: g.a }.into_expr()))
}

pub(crate) const NO_FORM: &str = "関数の並びを直交化するには、内積が要ります。H(f, g) = ∫ f(x) g(x) dx のように決めて、gramschmidt_H(1, x, x²) と書いてください";

/// [`FUNCTIONS`] の値（関数の並び）
fn functions(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let (op, n) = match args {
        [Expr::Num(op), Expr::Num(n), ..] => (if *op == 1.0 { Op::GramSchmidt } else { Op::Orthogonalize }, *n as usize),
        _ => return Err("内部エラー: 関数の並びの直交化".into()),
    };
    let args = &args[1..];
    let fs = args[2..2 + n].iter().map(|a| x.scalar(a)).collect::<Result<Vec<_>, _>>()?;
    let unit = Grid { rows: n, cols: n, a: (0..n * n).map(|k| Expr::Num(f64::from(u8::from(k / n == k % n)))).collect() };
    // 内積の表を、積分のまま正確に（スライダーが入れば、小数で）
    let mut used = Vec::new();
    args[2 + n..].iter().for_each(|a| a.collect_vars(&mut used));
    let slides = used.iter().any(|v| x.params.contains_key(v));
    let (exact, _) = crate::exact::with_work_limit(WORK, || {
        let mut c = crate::exact::convert::Converter::new(x.defs, x.params);
        args[2 + n..].iter().map(|a| c.term(a).ok().and_then(real).and_then(|t| engine(&t, true))).collect::<Option<Vec<_>>>()
    });
    let a = match exact.filter(|_| !slides) {
        Some(a) => a,
        None => args[2 + n..].iter().map(|a| x.scalar(a)).collect::<Result<Vec<_>, _>>().map_err(|e| format!("関数の内積を計算できません（{e}）"))?,
    };
    let t = Task { op, part: None, a: unit, form: Some(Grid { rows: n, cols: n, a }), b: None, count: 0, functions: true };
    let mut left = Vec::new();
    t.form.iter().flat_map(|g| &g.a).for_each(|e| e.collect_vars(&mut left));
    if let Some(v) = left.iter().find(|v| !x.params.contains_key(*v)) {
        return Err(format!("関数の内積が数になりません（{v} が残っています）"));
    }
    let g = solve(x, &t)?.remove(0);
    let items = (0..g.cols)
        .map(|k| {
            (0..n).fold(Expr::Num(0.0), |s, i| {
                let c = &g.a[i * g.cols + k];
                crate::diff::add(s, crate::diff::mul(c.clone(), fs[i].clone()))
            })
        })
        .collect::<Vec<Expr>>();
    if !slides && items.iter().map(Expr::node_count).sum::<usize>() < 400 {
        let shown: Option<Vec<String>> = (0..g.cols).map(|k| written_sum(x, &(0..n).map(|i| (&g.a[i * g.cols + k], &fs[i])).collect::<Vec<_>>())).collect();
        if let Some(s) = shown.map(|s| s.join("、")).filter(|s| !s.contains('#')) {
            crate::expand::add_note(&format!("直交化した関数: {s}"));
        }
    }
    Ok(Val::S(Expr::list(items)))
}

/// $\sum c_if_i$ の文（後ろの関数から。x² − 1/3）
fn written_sum(x: &Expander, terms: &[(&Expr, &Expr)]) -> Option<String> {
    let mut out = String::new();
    for (c, f) in terms.iter().rev() {
        let v = x.constant_value(c)?.re;
        if v == 0.0 {
            continue;
        }
        let mut convert = crate::exact::convert::Converter::new(x.defs, x.params);
        let size = if v < 0.0 { crate::diff::neg((*c).clone()) } else { (*c).clone() };
        let size = crate::exact::plain::text(&convert.term(&size).ok()?).unwrap_or_else(|| crate::equation::format_number(v.abs()));
        let f = crate::ellipsis::show::plain(f);
        let f = ["²", "³", "⁴", "⁵", "⁶"].iter().enumerate().fold(f, |f, (k, s)| f.replace(&format!("^{}", k + 2), s));
        let wide = f.contains(" + ") || f.contains(" − ") || f.starts_with('−');
        let body = match (size.as_str(), f.as_str()) {
            (s, "1") => s.to_string(),
            ("1", f) => f.to_string(),
            (s, f) => format!("{}{}", if s.contains(['/', '+', '−']) { format!("({s})") } else { s.into() }, if wide { format!("({f})") } else { f.into() }),
        };
        out.push_str(match (out.is_empty(), v < 0.0) {
            (true, false) => "",
            (true, true) => "−",
            (false, false) => " + ",
            (false, true) => " − ",
        });
        out.push_str(&body);
    }
    Some(out)
}

/// 桁数を決めた消去: `roundsolve(A, b, d)`（枢軸を選ばない）・`pivotsolve(A, b, d)`（列でいちばん大きい成分を枢軸に）。
/// 計算を 1 回するたびに 10 進 d 桁に丸める
fn rounded(x: &mut Expander, args: &[Expr], choose: bool) -> Result<Val, String> {
    let name = if choose { "pivotsolve" } else { "roundsolve" };
    let [a, b, d] = args else { return Err(format!("{name}(A, b, 桁の数) の形で書いてください")) };
    let mut r = Expanding(x);
    let (a, b) = (matrix(&mut r, a, name)?, matrix(&mut r, b, name)?);
    let Read::Scalar(d) = r.read(d)? else { return Err(format!("{name} の桁の数は、1 から 15 までの整数にしてください")) };
    let d = r.whole(&d).filter(|d| (1..=15).contains(d)).ok_or_else(|| format!("{name} の桁の数は、1 から 15 までの整数にしてください"))?;
    let n = a.rows;
    if n != a.cols || b.a.len() != n || n < 2 {
        return Err(format!("{name}(A, b, 桁の数) の A は正方行列、b は同じ大きさのベクトルにしてください"));
    }
    let numbers = |g: &[Expr]| crate::expand::numbers(g, x.params).ok_or_else(|| crate::eval::only_numbers(g, x.params, || format!("{name} の成分は、数とスライダーだけで書いてください")));
    let (a, b) = (numbers(&a.a)?, numbers(&b.a)?);
    crate::expand::add_note(&format!("1 回計算するたびに {d} 桁に丸めた消去の答え（{}）", if choose { "割る数に、列で絶対値が最大の成分を選ぶ" } else { "割る数を選ばない" }));
    match core::rounded_solve(n, &a, &b, d, choose) {
        Some(v) if v.iter().all(|v| v.is_finite()) => Ok(Val::S(Expr::Tuple(v.into_iter().map(Expr::Num).collect()))),
        _ => Err(format!("{d} 桁に丸めると、割る数が 0 になって解けません")),
    }
}

pub(crate) fn roundsolve(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    rounded(x, args, false)
}

pub(crate) fn pivotsolve(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    rounded(x, args, true)
}

/// 内積で測った長さ $\lVert x\rVert_G=\sqrt{x^*Gx}$（`‖x‖_G`。G は正方行列か、2 つのベクトルの関数）。下付きがその形でなければ None
pub(crate) fn weighted_norm(x: &mut Expander, args: &[Expr]) -> Result<Option<Val>, String> {
    let [a, Expr::Var(g)] = args else { return Ok(None) };
    let defs = crate::expand::current_defs();
    let pair = matches!(defs.get(g), Some(crate::expand::Def::Function { args, .. }) if args.len() == 2);
    if !pair && !(crate::expand::is_matrix_name(g) && !x.params.contains_key(g)) {
        return Ok(None);
    }
    let mut r = Expanding(x);
    let Read::Grid(v) = r.read(a)? else { return Ok(None) };
    if v.cols != 1 && v.rows != 1 {
        return Ok(None);
    }
    let n = v.a.len();
    let f = form(&mut r, &Expr::Var(g.clone()))?;
    let own = if let Form::Name(h) = &f { Some(h.clone()) } else { None };
    let t = table(&mut r, f, n)?;
    if let Some(h) = own {
        bilinear(&mut r, &h, &t, &same)?;
    }
    let sized: Option<Vec<C>> = t.a.iter().map(|e| x.constant_value(e).map(|z| C(z.re, z.im))).collect();
    if let Some(c) = sized {
        core::ldl(n, &c, TOL).map_err(|f| explain(Op::GramSchmidt, true, &f))?;
    }
    let turned: Vec<Expr> = v.a.iter().map(|e| if crate::parser::uses_i(e) { Expr::Call(Func::Conj, vec![e.clone()]) } else { e.clone() }).collect();
    let mut sum = Expr::Num(0.0);
    for i in 0..n {
        for j in 0..n {
            sum = crate::diff::add(sum, crate::diff::mul(turned[i].clone(), crate::diff::mul(t.a[i * n + j].clone(), v.a[j].clone())));
        }
    }
    Ok(Some(Val::S(Expr::Call(Func::Sqrt, vec![sum]))))
}

macro_rules! commands {
    ($($name:ident $op:ident),*) => {
        $(pub(crate) fn $name(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
            call(x, Op::$op, args)
        })*
    };
}
commands!(gramschmidt GramSchmidt, orthogonalize Orthogonalize, qr Qr, svd Svd, polar Polar, chol Cholesky, proj Project, lstsq LeastSquares, lowrank LowRank, inertia Inertia);

pub(crate) fn on_functions(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    functions(x, args)
}
