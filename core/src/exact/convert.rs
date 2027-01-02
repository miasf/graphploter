//! 展開の前の構文木 `Expr` → 厳密値の道の式 [`Term`]（計画 `docs/plan-exact-core.md` の EX2 の 2）。
//!
//! 展開の段（`expand.rs`）は積分・極限・∞ の和を f64 にし、`diff.rs` も数どうしを f64 にまとめるので、厳密値の道は通らない。
//! 解析した直後の木から作る:
//! - 数の字句は、最短の 10 進表記の分数（`0.3` → 3/10）。小数があったら `decimal` の印
//! - 定義した関数の呼び出し `f(2)` は、定義の本体に引数を入れる（再帰は深さ 32 まで）
//! - スライダーの文字は今の値（最短の 10 進表記の分数）、座標と媒介変数は文字 `Sym`、束縛された変数（Σ の添字）はその値
//! - 記法（`Binder`・`Op`）は [`handler`] の表にあるものだけ。表に無い記法は「まだ厳密に計算できません」
//! - 文字の性質（文書 7 の EX8・計画の 2.9）は式の形から決める: 座標と媒介変数は実数、∞ までの Σ の添字は整数、
//!   n → ∞ の数列の極限の n は自然数、定積分の変数は区間の中の実数、極限の変数は近づく先のそばの実数。
//!   束縛した中身は、その性質で書き換えてから（[`super::assume::refine`]）記法の計算に渡す。
//!   微分・不定積分・`@at` の変数には性質を付けない（`@at` で複素数の点に入れることがあるため）

use fieldnum::trees::CollectTree as _;
use super::assume::{self, Props, Sign};
use super::num::{self, Int, Rat};
use dashu::base::{Abs, BitTest, UnsignedAbs};
use std::collections::{BTreeMap, HashMap};
use super::term::{add, call, div, mul, neg, pow, sub, Atom, Term};
use super::{exhausted, Budget, Stop};
use crate::eval::Params;
use crate::expand::{Def, Defs};
use crate::parser::{BinOp, Constant, Expr};

/// 束縛の枠。関数の本体に入るときは `barrier` の枠を積み、その下の枠は見えなくする
struct Frame {
    vars: Vec<(String, Term)>,
    barrier: bool,
}

/// スライダーの行に書いた式 1 つ
#[derive(Clone)]
struct Written {
    text: String,
    /// 読んだ結果: そのときのスライダーの値と、式（値が合わない・読めないなら None）
    read: Option<(num_complex::Complex64, Option<Expr>)>,
}

thread_local! {
    /// スライダーの行に式で書いた値（文書 33 の TI6）。動かすと行は小数に書き直されるので、式が残るのは動かす前だけ
    static WRITTEN: std::cell::RefCell<BTreeMap<String, Written>> = const { std::cell::RefCell::new(BTreeMap::new()) };
}

/// スライダーの行の一覧（`a=pi/3`。改行区切り）を覚える。式を読むのは、使うときだけ（描く計算のたびに呼ばれるため）
pub fn set_written(rows: &str) {
    let out: BTreeMap<String, Written> = rows
        .lines()
        .filter_map(|row| row.split_once('='))
        // 画面の文では、ギリシャ文字の名前に波括弧が付く（{omega}=…）
        .map(|(name, body)| (name.trim().trim_matches(['{', '}']).to_string(), Written { text: body.to_string(), read: None }))
        .collect_tree();
    WRITTEN.with(|w| {
        let mut w = w.borrow_mut();
        // 同じ文なら、読んだ結果を残す
        if w.len() != out.len() || w.iter().zip(&out).any(|(a, b)| a.0 != b.0 || a.1.text != b.1.text) {
            *w = out;
        }
    });
}

/// 名前 `name` のスライダーの行に書いた式。式の値が今のスライダーの値と違うなら使わない
fn written_expr(name: &str, params: &Params) -> Option<Expr> {
    let now = *params.get(name)?;
    let row = WRITTEN.with(|w| w.borrow().get(name).cloned())?;
    if let Some((_, e)) = row.read.filter(|(v, _)| *v == now) {
        return e;
    }
    let e = crate::expand::isolated(|| {
        let value = crate::equation::eval_constant_complex(&row.text, params).ok()?;
        if (value - now).norm() > 1e-12 * now.norm().max(1.0) {
            return None;
        }
        // 展開すると無限和・積分が近似値になるので、読んだままの式で
        crate::parser::parse_with(&row.text, &crate::expand::names()).ok()
    });
    WRITTEN.with(|w| {
        if let Some(r) = w.borrow_mut().get_mut(name) {
            r.read = Some((now, e.clone()));
        }
    });
    e
}

/// 式で書いたスライダー `name` の、厳密な値。厳密に計算できない式・動かして小数になったスライダーを使う式なら None
pub(crate) fn written_term(name: &str, params: &Params) -> Option<Term> {
    fn rests(name: &str, params: &Params, depth: usize) -> bool {
        // 小数のスライダーは、書いた桁がそのまま値と言えるときだけ
        let Some(e) = written_expr(name, params) else { return depth > 0 && params.get(name).is_some_and(|c| !crate::belongs::is_rounded(c.re) && !crate::belongs::is_rounded(c.im)) };
        let mut vars = Vec::new();
        e.collect_vars(&mut vars);
        depth < 16 && !crate::belongs::has_rounded_number(&e) && vars.iter().filter(|v| params.contains_key(*v)).all(|v| rests(v, params, depth + 1))
    }
    if !rests(name, params, 0) {
        return None;
    }
    let defs = crate::expand::current_defs();
    super::with_work_limit(WRITTEN_WORK, || {
        let t = Converter::new(&defs, params).written_value(name)?;
        (!exhausted() && t.is_number()).then_some(t)
    })
    .0
}

/// 式で書いたスライダーなら `Some`（中身は、有理数に決まるときのその値）。小数だけの行・動かしたスライダーなら None
pub(crate) fn written_rational(name: &str, params: &Params) -> Option<Option<crate::exact::num::Rat>> {
    written_expr(name, params)?;
    Some(written_term(name, params).and_then(|t| t.as_rat().cloned()))
}

/// 行 `row` が、スライダーの行（`{alpha} = surd(2,3)`）そのものか
pub(crate) fn is_written_row(row: &str) -> bool {
    let tight = |t: &str| t.chars().filter(|c| !c.is_whitespace()).collect::<String>();
    row.split_once('=').is_some_and(|(n, body)| WRITTEN.with(|w| w.borrow().get(n.trim().trim_matches(['{', '}'])).is_some_and(|r| tight(&r.text) == tight(body))))
}

/// 式で書いたスライダーの行の、右辺の文（動かしていれば None）
pub(crate) fn written_text(name: &str, params: &Params) -> Option<String> {
    written_expr(name, params)?;
    WRITTEN.with(|w| w.borrow().get(name).map(|r| r.text.trim().to_string()))
}

/// [`written_term`] の仕事の量の上限
const WRITTEN_WORK: u64 = 300_000;

pub struct Converter<'a> {
    defs: &'a Defs,
    pub(crate) params: &'a Params,
    frames: Vec<Frame>,
    depth: usize,
    /// 求めた数列の項（漸化式を、番号ごとに 1 回だけ計算する）
    terms: HashMap<String, BTreeMap<i64, Term>>,
    /// 入力に小数の字句があった（答えも小数で出す。計画の 2.7）
    pub decimal: bool,
    /// 式そのものに小数があった（スライダーの値は数えない）
    pub literal_decimal: bool,
    /// 入力に、有効数字 16 桁以上の小数（計算の途中で丸めた数かもしれない）があった
    pub rounded: bool,
    /// 式は書いたままの形（展開で数に畳んでいない）。f64 で桁が落ちる数は、文に書いてある桁で読む
    pub as_written: bool,
    /// 四則と整数の関数以外の規則（極限・積分など）を使った。照らし合わせの相手が無いとき、答えを捨てる（計画の 2.4）
    pub analytic: bool,
    /// 多変数の極限を定理で決め、点の近くの高い精度の値とも照らし合わせた（[`crate::derivatives::strict`]）
    pub matched: bool,
    /// 入力に自然対数 `ln` があった（D5: 書き出しは `\ln`）
    pub uses_ln: bool,
    /// 行が不定積分だけなら（中身, 変数）。答えは原始関数で、微分して戻ることで確かめ、書き出しで + C を足す
    pub antiderivative: Option<(Term, String)>,
    /// 不定積分で使った規則の名前（文書 7 の D4）
    pub integral_rules: Vec<&'static str>,
    /// 2^53 を超える整数を、値が跳ぶ整数の関数（`mod`・`gcd` など）に渡した。今の道の f64 は下の桁を持てないので、
    /// 照らし合わせの相手にならない（文書 8 の DM0）
    pub beyond_f64: bool,
    /// 値が跳ぶ関数に、ちょうど整数になる引数を渡した（照らし合わせで f64 の道が 1 つずれうる）
    pub on_step: bool,
    /// スライダーの文字を今の値にせず、文字 `Sym` のままにする（式の表示 `f(x+2)` → $a(x+2)^2$。`expression.rs`）
    pub keep_params: bool,
    /// 片側の極限の中の、動く文字の近づき方（場合分けの条件を、近づく先のそばで決める。[`Converter::compared`]）
    near: Vec<(String, Nearby)>,
    /// 積分の変数の区間の中で、場合分けの条件の符号が変わる点（変数と、その点）。区間を分けるのに使う（[`split_integral`]）
    turns: Vec<(String, Term)>,
    /// 行列の関数の条件・主値の文（LaTeX。文書 37 の LN4）
    pub matrix_notes: Vec<String>,
    /// 行列の関数を使った（文字 t の残る行列も、答えとして出す）
    pub matrix_function: bool,
    /// 累次積分を、書いた順のまま計算する（順を替えて楽な形にしない。文書 41 の D4）
    pub keep_order: bool,
    /// 文字の性質（EX8）。座標・媒介変数は出てきたときに実数、束縛した文字は記法ごとに決めて、束縛の外で戻す
    pub assume: assume::Assumptions,
}

/// 動く文字の、近づき方
#[derive(Clone)]
enum Nearby {
    /// 点へ、片側（1: 右、−1: 左）から
    Moves(super::limit::Point, i32),
    /// 微分する文字に、後で入れる値。条件が等号になる点では、そのまわりで場合が変わるので決めない
    Is(Term),
    /// 積分の変数が動く、2 つの端の間（端は入れない。どちらの端が大きくてもよい）
    Between(super::limit::Point, super::limit::Point),
}

/// 記法の厳密な計算（文書 8 の各ステップが 1 つずつ足す）
type Handler = fn(&mut Converter, &str, &[Expr], &Expr) -> Result<Term, Stop>;

/// 値が整数で跳ぶ関数（引数の下の桁が答えを変える）
fn jumps_on_integers(f: crate::functions::Func) -> bool {
    use crate::functions::Func::*;
    matches!(f, Mod | Gcd | Lcm | Totient | ModInv | IsPrime | Floor | Ceil | Round | Moebius | Mangoldt | DivisorSigma | PrimeOmega | PrimeBigOmega | PrimePi
        | LegendreSymbol | JacobiSymbol)
}

/// 数で、分子か分母が 2^53 を超える（f64 でちょうど持てないかもしれない）
fn beyond_f64(t: &Term) -> bool {
    t.as_rat().is_some_and(|q| q.numerator().unsigned_abs().bit_len() > 53 || q.denominator().bit_len() > 53)
}

/// ベクトルの長さ $\sqrt{\sum\lvert c\rvert^2}$。i のある成分は (実部)² + (虚部)²
fn length(items: &[Term]) -> Result<Term, Stop> {
    let square = |t: &Term| mul(vec![t.clone(), t.clone()]);
    let mut out = Vec::new();
    for t in items {
        if super::term::has_i(t) {
            let (re, im) = super::term::re_im(t).ok_or_else(|| Stop::NotFound("成分の実部と虚部を分けられません".into()))?;
            out.extend([square(&re), square(&im)]);
        } else {
            out.push(square(t));
        }
    }
    Ok(pow(add(out), Term::rat(1, 2)))
}

/// 束縛する記法（`Binder { op, … }`）の表
fn handler(op: &str) -> Option<Handler> {
    match op {
        "sum" => Some(finite_sum),
        "prod" => Some(finite_prod),
        "diff" => Some(derivative),
        "lim" => Some(limit_handler),
        "int" => Some(integral_handler),
        "evaldiff" => Some(evaluation_difference),
        "seqlim" => Some(seqlimit_handler),
        "limsup" => Some(|c, var, args, body| tail_limit(c, true, var, args, body)),
        "liminf" => Some(|c, var, args, body| tail_limit(c, false, var, args, body)),
        "res" => Some(super::residue::res_handler),
        "coef" => Some(super::coefficient::handler),
        "max" => Some(|c, var, args, body| super::extremum::handler(c, true, true, var, args, body)),
        "min" => Some(|c, var, args, body| super::extremum::handler(c, false, true, var, args, body)),
        "sup" => Some(|c, var, args, body| super::extremum::handler(c, true, false, var, args, body)),
        "inf" => Some(|c, var, args, body| super::extremum::handler(c, false, false, var, args, body)),
        // 主値・有限部分（文書 41 の CG3）
        "pvint" => Some(|c, var, args, body| agreed_integral(c, "pvint", var, args, body)),
        crate::parser::FP_INT => Some(|c, var, args, body| agreed_integral(c, crate::parser::FP_INT, var, args, body)),
        // 多変数の極限（文書 8 の LM3）
        "mlim" => Some(super::multilimit::mlim_handler),
        // 量が近づく極限（文書 28 の RL3）
        crate::parser::PLIM => Some(crate::netlimit::exact::handler),
        _ => None,
    }
}

/// 記法の数値の道（EX10）: 厳密値の規則を使わずに、元の積分・和・極限を数値で計算する記法の表（[`super::hiprec`]）。
/// 表に無い記法（微分・不定積分・評価の角括弧）を含む式は、高い精度の数値を出さない（照らし合わせは今の f64 の道に戻る）
pub fn numeric_notation(op: &str) -> Option<super::hiprec::Notation> {
    use super::hiprec::Notation;
    match op {
        "sum" => Some(Notation::Sum),
        "prod" => Some(Notation::Prod),
        "int" => Some(Notation::Integral),
        "lim" => Some(Notation::Limit),
        "seqlim" => Some(Notation::SeqLimit),
        _ => None,
    }
}

impl<'a> Converter<'a> {
    pub fn new(defs: &'a Defs, params: &'a Params) -> Self {
        Converter { defs, params, frames: Vec::new(), depth: 0, terms: HashMap::new(), decimal: false, literal_decimal: false, rounded: false, as_written: false, analytic: false, matched: false, uses_ln: false, antiderivative: None, integral_rules: Vec::new(), keep_params: false, beyond_f64: false, on_step: false, matrix_notes: Vec::new(), matrix_function: false, keep_order: false, near: Vec::new(), turns: Vec::new(), assume: assume::Assumptions::new() }
    }

    /// 定義とスライダー（ほかのファイルにある記法の計算が、式を読み直すのに使う）
    pub fn context(&self) -> (&'a Defs, &'a Params) {
        (self.defs, self.params)
    }

    fn lookup(&self, name: &str) -> Option<Term> {
        for f in self.frames.iter().rev() {
            if let Some((_, t)) = f.vars.iter().rev().find(|(n, _)| n == name) {
                return Some(t.clone());
            }
            if f.barrier {
                break;
            }
        }
        None
    }

    /// 名前に値を結び付けて `e` を変換する（漸化式の右辺の $a_{n-1}$ を文字にするときなど。文書 8 の DM2）
    pub fn term_with(&mut self, vars: Vec<(String, Term)>, e: &Expr) -> Result<Term, Stop> {
        self.frames.push(Frame { vars, barrier: false });
        let r = self.term(e);
        self.frames.pop();
        r
    }

    /// 決めていない文字 `free` を文字のまま（`whole` は整数、ほかは実数として）変換する（文書 41 の CG4 の、文字の等式）
    pub(crate) fn with_letters(&mut self, free: &[String], whole: &[String], e: &Expr) -> Result<Term, Stop> {
        for n in free {
            self.assume.set(n, if whole.contains(n) { Props::INTEGER } else if crate::letter_kinds::is_complex(n) { Props::NONE } else { Props::REAL });
        }
        self.term_with(free.iter().map(|n| (n.clone(), Term::Sym(n.clone()))).collect(), e)
    }

    /// 多項式 `body`（文字 `var`）の、範囲 `args` の中の根がちょうど 1 つで、有理数なら、その値
    fn only_root(&mut self, var: &str, args: &[Expr], body: &Expr) -> Result<Term, Stop> {
        let no = |why: &str| Stop::NotFound(format!("条件で決まる値を、式で書けません（{why}）"));
        let t = self.term_with(vec![(var.to_string(), Term::Sym(var.into()))], body)?;
        let p = super::poly::to_poly(&t, var).ok_or_else(|| no("多項式の等式でない"))?;
        let budget = super::Budget::new(200_000);
        let ends: Vec<f64> = args.iter().map(|a| a.infinity_sign().map_or(if let Expr::Num(v) = a { *v } else { f64::NAN }, |s| f64::from(s) * f64::INFINITY)).collect();
        let inside = |v: f64| ends.len() >= 2 && ends[0] <= v && v <= ends[1];
        let all = super::roots::real_roots_f64(&p, &budget).map_err(|_| no("根を調べ切れない"))?;
        let near: Vec<f64> = all.into_iter().filter(|v| inside(*v)).collect();
        let [one] = near[..] else { return Err(no("1 つに決まらない")) };
        let found = super::poly::rational_roots(&p, &budget).map_err(|_| no("根を調べ切れない"))?;
        let hit = found.into_iter().find(|r| (r.to_f64().value() - one).abs() <= 1e-9 * (1.0 + one.abs()));
        hit.map(Term::Num).ok_or_else(|| no("分数でない根"))
    }

    /// [`Converter::framed`] のうち、文字がその文字のままでないもの（関数に渡した値など）
    fn replaced(&self, e: &Expr) -> bool {
        self.frames.iter().flat_map(|f| &f.vars).any(|(n, v)| e.uses_var(n) && !matches!(v, Term::Sym(s) if s == n))
    }

    /// 式が、関数の仮引数など、いま値を結び付けている文字を使っているか（行の外の定義から読む命令には渡せない。同じ名前の行列と取り違える）
    fn framed(&self, args: &[Expr]) -> bool {
        self.frames.iter().flat_map(|f| &f.vars).any(|(n, _)| args.iter().any(|a| a.uses_var(n)))
    }

    /// 引数の行列を先に計算して、有理数の成分の行列にそろえた引数（仮引数・逆行列 A⁻¹ も、特異値の命令がそのまま読めるように）。
    /// 2 列以上の有理数の行列でなければ None
    fn plain_matrix(&mut self, args: &[Expr]) -> Option<Vec<Expr>> {
        let (first, rest) = args.split_first()?;
        let m = super::matrix::EMat::of_term(&self.term(first).ok()?).filter(|m| m.cols > 1)?;
        let part = |v: f64| (v.abs() < 9e15).then_some(Expr::Num(v));
        let items = m
            .a
            .iter()
            .map(|t| {
                let Term::Num(q) = t else { return None };
                let (n, d) = (part(q.numerator().to_string().parse().ok()?)?, part(q.denominator().to_string().parse().ok()?)?);
                Some(if d == Expr::Num(1.0) { n } else { Expr::Bin(BinOp::Div, Box::new(n), Box::new(d)) })
            })
            .collect::<Option<Vec<_>>>()?;
        Some(std::iter::once(Expr::Matrix { rows: m.rows, cols: m.cols, items }).chain(rest.iter().cloned()).collect())
    }

    /// 条件が全部、有理数どうしの比べになる場合分けの、当てはまる値。番号の付いた成分 $p_i$（`@cases(p_1,i=1;p_2,i=2)`）は、
    /// Σ・Π が番号を入れると必ずここに来る
    fn chosen_case(&mut self, cases: &[Expr]) -> Result<Term, Stop> {
        let unknown = || Stop::NotFound(NO_CASE.into());
        for case in cases {
            let Expr::Op { op, args } = case else { return Err(unknown()) };
            let [value, conditions @ ..] = args.as_slice() else { return Err(unknown()) };
            if op != "case" {
                return Err(unknown());
            }
            let mut holds = true;
            for c in conditions {
                holds &= self.condition(c)?.ok_or_else(unknown)?;
            }
            if holds {
                return self.term(value);
            }
        }
        Err(unknown())
    }

    /// 場合分けの条件 1 つが成り立つか。決まらなければ None
    pub(crate) fn condition(&mut self, c: &Expr) -> Result<Option<bool>, Stop> {
        use crate::parser::Formula;
        match c {
            Expr::Op { op, args } => {
                let Some(rels) = op.strip_prefix("rel:") else { return Ok(None) };
                self.chain(args, rels)
            }
            Expr::Cond(f) => self.condition_formula(f),
            _ => Ok(None),
        }
        .map(|r| r.filter(|_| !matches!(c, Expr::Cond(f) if matches!(**f, Formula::Set(_)))))
    }

    fn condition_formula(&mut self, f: &crate::parser::Formula) -> Result<Option<bool>, Stop> {
        use crate::parser::{Formula, Rel};
        Ok(match f {
            Formula::True => Some(true),
            Formula::False => Some(false),
            Formula::Chain(c) => {
                let rels: String = c.rels.iter().map(|r| match r {
                    Rel::Eq => '=',
                    Rel::Lt => '<',
                    Rel::Le => '≤',
                    Rel::Gt => '>',
                    Rel::Ge => '≥',
                }).collect();
                self.chain(&c.exprs, &rels)?
            }
            Formula::Ne(a, b) => self.chain(&[a.clone(), b.clone()], "=")?.map(|t| !t),
            Formula::Not(a) => self.condition_formula(a)?.map(|t| !t),
            Formula::And(v) | Formula::Or(v) => {
                let and = matches!(f, Formula::And(_));
                let mut all = Some(and);
                for g in v {
                    match self.condition_formula(g)? {
                        Some(t) if t != and => return Ok(Some(!and)),
                        Some(_) => {}
                        None => all = None,
                    }
                }
                all
            }
            // 数・点が集合に入るか（分数で正確に決まるときだけ）
            Formula::In(p, s) => {
                let items = match p {
                    Expr::Tuple(v) => v.clone(),
                    Expr::Var(n) => match crate::expand::defined_point(n) {
                        Some(Expr::Tuple(v)) => v,
                        _ => vec![p.clone()],
                    },
                    p => vec![p.clone()],
                };
                let mut point = Vec::new();
                for i in &items {
                    let Some(q) = self.term(i)?.as_rat().cloned() else { return Ok(None) };
                    point.push(q);
                }
                crate::value_logic::finite::holds_point(s, &point, self.params)
            }
            _ => None,
        })
    }

    fn chain(&mut self, args: &[Expr], rels: &str) -> Result<Option<bool>, Stop> {
        let sides = args.iter().map(|a| self.term(a)).collect::<Result<Vec<_>, _>>()?;
        let mut all = true;
        for (w, r) in sides.windows(2).zip(rels.chars()) {
            let Some(s) = self.compared(&w[0], &w[1]) else { return Ok(None) };
            all &= match r {
                '<' => s < 0,
                '≤' => s <= 0,
                '>' => s > 0,
                '≥' => s >= 0,
                '=' => s == 0,
                '≠' => s != 0,
                _ => return Ok(None),
            };
        }
        Ok(Some(all))
    }

    /// $a-b$ の符号。動く文字が残るときは、近づく先のそば（片側）での符号
    fn compared(&mut self, a: &Term, b: &Term) -> Option<i32> {
        let mut d = sub(a.clone(), b.clone());
        let mut held = false;
        for (v, n) in self.near.iter().rev() {
            if let Nearby::Is(t) = n {
                if super::solve::contains(&d, v) {
                    held |= t.is_number();
                    d = super::diff::subst_checked(&d, v, t).ok()?;
                }
            }
        }
        self.near_sign(&d, self.near.len()).filter(|s| !(held && *s == 0))
    }

    /// 数でない式の符号: 動く文字を内側（`near` の後ろ）から順に、近づく先のそば・積分の区間の中で決める。`top` より外側の文字だけを見る。
    /// 積分の区間の中で符号が変わる 1 次式なら、変わる点を `turns` に残して `None`
    fn near_sign(&mut self, d: &Term, top: usize) -> Option<i32> {
        use super::limit::{limit, Lim, Point};
        let zero = |t: &Term| t.is_zero() || super::ball::is_zero(t, &mut Vec::new()) == Some(true);
        if d.is_number() {
            return if zero(d) { Some(0) } else { super::values::real_sign(d) };
        }
        let at = (0..top.min(self.near.len())).rev().find(|k| super::solve::contains(d, &self.near[*k].0))?;
        let (v, way) = self.near[at].clone();
        match way {
            Nearby::Is(_) => None,
            Nearby::Moves(to, side) => {
                // 0 に近づくときは、0 になる速さで割って符号を見る
                let step = match &to {
                    Point::Finite(p) if side > 0 => sub(Term::Sym(v.clone()), p.clone()),
                    Point::Finite(p) => sub(p.clone(), Term::Sym(v.clone())),
                    Point::PlusInf => pow(Term::Sym(v.clone()), Term::int(-1)),
                    Point::MinusInf => super::term::neg(pow(Term::Sym(v.clone()), Term::int(-1))),
                };
                for k in 0..=6 {
                    let scaled = if k == 0 { d.clone() } else { div(d.clone(), pow(step.clone(), Term::int(k))) };
                    match limit(&scaled, &v, &to, side) {
                        Ok(Lim::PlusInf) => return Some(1),
                        Ok(Lim::MinusInf) => return Some(-1),
                        Ok(Lim::Value(l)) if l.is_number() && zero(&l) => {}
                        Ok(Lim::Value(l)) => return self.near_sign(&l, at).filter(|s| *s != 0),
                        Err(_) if k == 0 => return None,
                        Err(_) => {}
                    }
                }
                None
            }
            Nearby::Between(p, q) => {
                let (a, b) = super::infinite_sum::linear_in(d, &v)?;
                let end = |p: &Point, c: &mut Self| match p {
                    Point::Finite(t) => c.near_sign(&add(vec![mul(vec![a.clone(), t.clone()]), b.clone()]), at),
                    Point::PlusInf => c.near_sign(&a, at),
                    Point::MinusInf => c.near_sign(&a, at).map(|s| -s),
                };
                let (s, t) = (end(&p, self)?, end(&q, self)?);
                if s * t < 0 {
                    self.turns.push((v, super::term::neg(div(b, a))));
                    return None;
                }
                Some(if s != 0 { s } else { t })
            }
        }
    }

    /// ブール関数の係数・拡張・雑音安定性（文書 32 の BA4）。`at` は後ろの括弧の引数 $\operatorname{walsh}(f)(0,0,1)$。無ければ、
    /// 値が関数のものは座標（定義の中なら、その引数）に当てはめる
    fn walsh_form(&mut self, op: &str, args: &[Expr], at: Option<&Expr>) -> Result<Term, Stop> {
        use crate::expand::{arg_name, Expander, Val};
        let e = Expr::Op { op: op.into(), args: args.to_vec() };
        let (arity, body) = match Expander::new(self.defs, self.params).val(&e).map_err(Stop::NotFound)? {
            Val::Fn { arity, body } => (arity, body),
            Val::S(v) if at.is_none() => return self.term(&v),
            Val::S(_) => return Err(Stop::NotFound("数の後ろの括弧は、引数になりません".into())),
        };
        let values: Vec<Term> = match at {
            Some(Expr::Tuple(items)) => items.iter().map(|a| self.term(a)).collect::<Result<_, _>>()?,
            Some(a) => {
                let v = self.term(a)?;
                match super::matrix::EMat::of_term(&v) {
                    Some(m) if m.rows == 1 || m.cols == 1 => m.a,
                    _ => vec![v],
                }
            }
            None => {
                let formal: Vec<String> = self.frames.last().map(|f| f.vars.iter().map(|v| v.0.clone()).collect()).unwrap_or_default();
                let named: Vec<String> = (0..arity).map(crate::equation::coord_name).collect();
                let names = if formal.len() == arity && !named.iter().any(|n| formal.contains(n)) { formal } else { named };
                names.into_iter().map(|n| self.term(&Expr::Var(n))).collect::<Result<_, _>>()?
            }
        };
        if values.len() != arity {
            return Err(Stop::NotFound(format!("{op} の後ろの引数は {arity} 個です")));
        }
        let body = self.apart(&body, &values);
        self.frames.push(Frame { vars: values.into_iter().enumerate().map(|(k, v)| (arg_name(k), v)).collect(), barrier: true });
        let r = self.term(&body);
        self.frames.pop();
        r
    }

    /// 番号の範囲（整数で、200 項まで）
    fn whole_range(&mut self, args: &[Expr]) -> Option<(i64, i64)> {
        let mut end = |e: &Expr| self.term(e).ok().and_then(|t| t.as_rat().and_then(num::as_int)).and_then(|k| i64::try_from(&k).ok());
        let (lo, hi) = (end(&args[0])?, end(&args[1])?);
        (lo <= hi && hi - lo < 200).then_some((lo, hi))
    }

    /// 項が組・単位ベクトルの数列 $x_j=e_{1+(j\bmod n)}$ を使うか
    fn vector_items(&self, body: &Expr) -> bool {
        let found = std::cell::Cell::new(false);
        body.rewrite(&|e| {
            if let Expr::Index { name, .. } = e {
                if let Some((_, item)) = self.defs.seq(name).and_then(|s| s.explicit()) {
                    item.rewrite(&|x| {
                        found.set(found.get() || matches!(x, Expr::Tuple(_)) || matches!(x, Expr::Op { op, .. } if op == "unitvec" || op == "onesvec"));
                        None
                    });
                }
            }
            None
        });
        found.get()
    }

    /// 項が行列・ベクトルの和・積か（初めの項を計算して見る）
    fn folds(&mut self, var: &str, args: &[Expr], body: &Expr) -> bool {
        let Some((lo, _)) = self.whole_range(args) else { return false };
        self.term_with(vec![(var.to_string(), Term::int(lo))], body).is_ok_and(|t| super::matrix::EMat::of_term(&t).is_some())
    }

    fn matrix_fold(&mut self, sum: bool, var: &str, args: &[Expr], body: &Expr) -> Result<Term, Stop> {
        let (lo, hi) = self.whole_range(args).ok_or_else(|| Stop::NotFound("行列の和の範囲が整数に決まりません".into()))?;
        let mut out: Option<Term> = None;
        for k in lo..=hi {
            let t = self.term_with(vec![(var.to_string(), Term::int(k))], body)?;
            out = Some(match out {
                None => t,
                Some(acc) => linear_bin(if sum { BinOp::Add } else { BinOp::Mul }, &acc, &t)?.ok_or_else(|| Stop::NotFound("行列の和・積の形が合いません".into()))?,
            });
        }
        out.ok_or_else(|| Stop::NotFound("和の範囲が空です".into()))
    }

    /// 行列の部分・後ろの添字・成分ごとのべき・vec（文書 37 の LN1）
    fn matrix_part(&mut self, op: &str, args: &[Expr]) -> Result<Term, Stop> {
        use super::matrix::{self as m, EMat};
        use crate::views::matrix_language as words;
        let first = args.first().ok_or_else(|| Stop::NotFound(format!("@{op} の引数がありません")))?;
        let value = self.term(first)?;
        let matrix = EMat::of_term(&value);
        if op == "falling" && matrix.is_none() {
            let e = crate::ellipsis::number_notation(op, args.to_vec()).map_err(Stop::NotFound)?;
            return self.term(&e);
        }
        let Some(a) = matrix else { return Err(Stop::NotFound("行列を書いてください".into())) };
        let mut whole = |e: &Expr| {
            let k = self.term(e).ok().and_then(|t| t.as_rat().and_then(num::as_int));
            k.and_then(|k| i64::try_from(&k).ok()).ok_or_else(|| "行列の成分の番号が整数に決まりません".to_string())
        };
        match (op, args) {
            ("submat", [_, r, c]) => Ok(m::taken(&a, &words::chosen(r, c, &mut whole).map_err(Stop::NotFound)?)?.into_term()),
            ("falling", [_, at]) => Ok(m::taken(&a, &words::written(at, a.rows, a.cols, &mut whole).map_err(Stop::NotFound)?)?.into_term()),
            ("hadamardpow", [_, n]) => {
                let n = self.term(n)?;
                Ok(EMat { rows: a.rows, cols: a.cols, a: a.a.iter().map(|t| pow(t.clone(), n.clone())).collect() }.into_term())
            }
            ("vec", [_]) => Ok(EMat { rows: a.a.len(), cols: 1, a: a.transpose().a }.into_term()),
            _ => Err(Stop::NotFound(format!("@{op} の引数の数が違います"))),
        }
    }

    /// 段・折れ目のある区間ごとの多項式の定積分。スライダーは小数の値で計算するので、関数の引数の文字を使う・文字のまま残す・
    /// 値を式で書いた（1/3 など）ときは None
    fn pieced(&mut self, var: &str, lo: &Expr, hi: &Expr, body: &Expr) -> Option<Term> {
        let names = |list: &[&Expr]| {
            let mut out = Vec::new();
            list.iter().for_each(|e| e.collect_vars(&mut out));
            out.retain(|n| n != var);
            out
        };
        if names(&[lo, hi, body]).iter().any(|n| self.lookup(n).is_some()) {
            return None;
        }
        let (v, [lo, hi, body]) = crate::expand::Expander::new(self.defs, self.params).pieced_integral(var, lo, hi, body)?;
        let used: Vec<String> = names(&[&lo, &hi, &body]).into_iter().filter(|n| self.params.contains_key(n)).collect();
        if self.keep_params && !used.is_empty() || used.iter().any(|n| written_expr(n, self.params).is_some_and(|e| !matches!(e, Expr::Num(_)))) {
            return None;
        }
        // 小数で書いた式の答えは、小数で見せる
        let decimal = std::cell::Cell::new(used.iter().any(|n| self.params[n].re.fract() != 0.0));
        for e in [&lo, &hi, &body] {
            e.rewrite(&|e| {
                if matches!(e, Expr::Num(v) if v.fract() != 0.0) {
                    decimal.set(true);
                }
                None
            });
        }
        self.decimal |= decimal.get();
        Some(v.term())
    }

    /// 高さの動く集合の大きさ $\nu(\{f\ge t\})$ を $t$ で積む積分なら、切れ目ごとに分けた値（文書 41 の CG8）
    fn layered(&mut self, op: &str, var: &str, args: &[Expr], body: &Expr) -> Option<Result<Term, Stop>> {
        // 段・折れ目で割った区間ごとの多項式（⌊・⌋・sign・場合分け）
        if let ("int", [lo, hi]) = (op, args) {
            if let Some(v) = self.pieced(var, lo, hi, body) {
                return Some(Ok(v));
            }
        }
        let e = if op == "int" { crate::views::measure::lebesgue::exact_levels(var, args, body, self.params)? } else { return None };
        Some(self.term(&e))
    }

    /// 分野ごとの見方の命令のうち、∫ と数の式に直せるもの（[`crate::views::darboux::exact_form`]・[`crate::views::measure::exact_form`]）
    fn view_form(&mut self, op: &str, args: &[Expr]) -> Result<Term, Stop> {
        if crate::views::opened::values::is_name(op) {
            let e = crate::views::opened::values::extreme(&mut crate::expand::Expander::new(self.defs, self.params), args, op == crate::views::opened::values::MOST).map_err(Stop::NotFound)?;
            return self.term(&e);
        }
        if matches!(op, "pinv" | "adj" | "diag") {
            return self.matrix_op(op, args);
        }
        if matches!(op, "submat" | "falling" | "hadamardpow" | "vec") {
            return self.matrix_part(op, args);
        }
        if op == crate::areas::blade::NAME {
            return crate::areas::blade::exact(&args.iter().map(|a| self.term(a)).collect::<Result<Vec<_>, _>>()?);
        }
        // 小行列と、符号を付けない置換の和（文書 35 の DT1）
        if let ("minor", [a, i, j]) = (op, args) {
            let t = self.term(a)?;
            let (i, j) = (self.integer(i, "除く行の番号")?, self.integer(j, "除く列の番号")?);
            let m = super::matrix::EMat::of_term(&t).ok_or_else(|| Stop::NotFound("小行列には、行列を書いてください".into()))?;
            return Ok(m.without(&i, &j).ok_or_else(|| Stop::NotFound("その行と列は除けません".into()))?.into_term());
        }
        if let ("perm", [a]) = (op, args) {
            let t = self.term(a)?;
            return super::matrix::EMat::of_term(&t).and_then(|m| m.permanent()).ok_or_else(|| Stop::NotFound("パーマネントは正方行列で使えます".into()));
        }
        // 道の反復積分（views/histories/paths.rs）
        if crate::views::histories::paths::is_name(op) {
            return crate::views::histories::paths::exact(self, op, args);
        }
        // 並びの 1 番目より前を 0 とした項（views/histories/lags.rs）
        if let (crate::views::histories::lags::PAST, [of, index]) = (op, args) {
            let k = i64::try_from(&self.integer(index, "並びの番号")?).unwrap_or(i64::MAX);
            return match of {
                _ if k < 1 => Ok(Term::zero()),
                Expr::Var(name) => self.term(&Expr::Index { name: name.clone(), index: Box::new(index.clone()) }),
                Expr::List(items, _) => self.term(items.get(k as usize - 1).ok_or_else(|| Stop::NotFound("入力の並びより後の番号です".into()))?),
                _ => Err(Stop::NotFound("並びの項の形が違います".into())),
            };
        }
        // 掃き出し・分解の部品・右に並べた行列（文書 37 の LN3）
        if crate::views::elimination::values::is_name(op) {
            let value = self.term(args.last().ok_or_else(|| Stop::NotFound(format!("{op} の引数がありません")))?)?;
            return crate::views::elimination::values::exact(op, args, &value).map_err(Stop::NotFound);
        }
        // データの分位（並べた値の間を 1 次式でつなぐ。文書 33）
        if let ("quantile", [data, p]) = (op, args) {
            let (Term::List(v), p) = (self.term(data)?, self.term(p)?) else { return Err(Stop::NotFound("分位の正確な値は、数のデータだけで出します".into())) };
            let unclear = || Stop::NotFound("データの大小か、割合 p が正確に決まりません".into());
            let mut keyed = v.iter().map(|t| super::ball::value(t, 64).ok().map(|b| (b.to_f64().0, t.clone())).filter(|_| t.is_number())).collect::<Option<Vec<_>>>().ok_or_else(unclear)?;
            keyed.sort_by(fieldnum::sorts::by_first);
            if keyed.windows(2).any(|w| w[1].0 - w[0].0 <= 1e-12 * w[0].0.abs().max(1.0) && w[0].1 != w[1].1) {
                return Err(unclear());
            }
            let p = p.as_rat().filter(|p| num::sign(p) >= 0 && **p <= Rat::ONE).cloned().ok_or_else(unclear)?;
            let last = keyed.len().checked_sub(1).ok_or_else(unclear)?;
            let at = p * Rat::from(Int::from(last));
            let k = usize::try_from(at.floor()).map_err(|_| unclear())?.min(last);
            let part = Term::Num(at - Rat::from(Int::from(k)));
            let low = keyed[k].1.clone();
            let high = keyed[(k + 1).min(last)].1.clone();
            return Ok(super::commands::expand(&add(vec![low.clone(), mul(vec![part, sub(high, low)])])));
        }
        if op == "beside" {
            return self.beside(args);
        }
        // 大きい順の固有値 λ_k(H)（文書 37 の LN8）
        if let (crate::views::conditions::EIGEN, [k, m]) = (op, args) {
            let m = super::matrix::EMat::of_term(&self.term(m)?).ok_or_else(|| Stop::NotFound("λ_k(M) の M は、行列にしてください".into()))?;
            return crate::views::conditions::exact_eigenvalue(k, &m);
        }
        if op == crate::views::decompose::values::TABLE {
            return crate::views::decompose::exact_table(self, args);
        }
        if let Some(d) = crate::views::decompose::values::Op::of(op) {
            return crate::views::decompose::exact(self, d, args);
        }
        if crate::views::walsh::FUNCTIONS.contains(&op) {
            return self.walsh_form(op, args, None);
        }
        if matches!(op, "jacobian" | "jacobianof" | "hessian") {
            return self.jacobian(op, args);
        }
        if op == crate::views::tensor_uses::weights::NAME {
            let v = args.iter().map(|a| self.term(a)).collect::<Result<Vec<_>, _>>()?;
            return crate::views::tensor_uses::weights::exact(v);
        }
        if let (crate::views::tensor_uses::entropy::PLOGP, [p, b]) = (op, args) {
            return Ok(crate::views::tensor_uses::entropy::exact_plogp(self.term(p)?, self.term(b)?));
        }
        if let (crate::views::tensor_uses::strain::SLOPE, [f, i, j, ..]) = (op, args) {
            let (i, j) = (self.integer(i, "偏微分の番号")?, self.integer(j, "偏微分の番号")?);
            let m = super::matrix::EMat::of_term(&self.jacobian("jacobian", &crate::views::tensor_uses::strain::whole(f, args))?);
            let at = |k: &num::Int| usize::try_from(k).ok().and_then(|k| k.checked_sub(1));
            return match (m, at(&i), at(&j)) {
                (Some(m), Some(i), Some(j)) if i < m.rows && j < m.cols => Ok(m.at(i, j).clone()),
                _ => Err(Stop::NotFound("偏微分の番号が、成分か変数の数を超えています".into())),
            };
        }
        // 出力の情報の量（文書 32 の BA11）は、対数の式の値
        if op == "entropy" {
            // 密度行列・確率の並び
            if let Some(v) = crate::views::tensor_uses::entropy::value(&mut crate::expand::Expander::new(self.defs, self.params), args) {
                v.map_err(Stop::NotFound)?;
                let t = self.term(&args[0])?;
                return crate::views::tensor_uses::entropy::exact(&t);
            }
            let e = crate::views::edge_bits::entropy(&mut crate::expand::Expander::new(self.defs, self.params), args).map_err(Stop::NotFound)?;
            return match e {
                crate::expand::Val::S(e) => self.term(&e),
                crate::expand::Val::Fn { .. } => Err(Stop::NotFound("entropy(f) は数です".into())),
            };
        }
        // ρ(M)² の引数は [M, M²]、スライダー ρ との積なら [括弧の中, 後ろの因子]（数値の道の `views::subspaces::values::radius` と同じ読み）
        match (op, args) {
            ("specrad", [_, factor]) if self.params.contains_key("rho") => {
                return self.term(&Expr::Bin(BinOp::Mul, Box::new(Expr::Var("rho".into())), Box::new(factor.clone())));
            }
            ("specrad", [m, Expr::Bin(BinOp::Pow, base, k)]) if **base == *m => {
                let radius = Expr::Op { op: op.into(), args: vec![m.clone(), m.clone()] };
                return self.term(&Expr::Bin(BinOp::Pow, Box::new(radius), k.clone()));
            }
            _ => {}
        }
        let ready = if matches!(op, "sigmamin" | "sigmamax" | "cond" | "specrad" | "lpnorm") {
            let ready = self.plain_matrix(args);
            if ready.is_none() && self.framed(args) {
                return Err(Stop::NotFound("関数に渡した行列の特異値・固有値は、まだ厳密に計算できません".into()));
            }
            ready
        } else {
            None
        };
        let args = ready.as_deref().unwrap_or(args);
        // 付値 ν_p(n)・p 進の絶対値（Σ・Π の番号に数を入れた後の、有理数の値）
        if let ("valuation" | "padicabs", [p, x]) = (op, args) {
            let (p, x) = (self.term(p)?, self.term(x)?);
            return crate::textbook::padic::exact(op == "padicabs", &p, &x).map_err(Stop::NotFound);
        }
        // とびとびの微積分・q 解析・分数階（文書 41 の CG4）
        if let Some(form) = crate::discrete::exact_form(self.defs, self.params, op, args) {
            return self.term(&form.map_err(Stop::NotFound)?);
        }
        let form = crate::views::matrix_rows::exact_norm(op, args, self.params).or_else(|| crate::views::subspaces::values::exact_form(op, args, self.params)).or_else(|| crate::views::chain::values::exact_form(self.defs, self.params, op, args)).or_else(|| crate::views::darboux::exact_form(self.defs, self.params, op, args)).or_else(|| crate::views::measure::exact_form(op, args, self.params)).or_else(|| crate::views::random::exact_form(self.defs, self.params, op, args));
        match form {
            Some(Ok(e)) => self.term(&e),
            Some(Err(why)) => crate::views::matrix_values::exact_singular(op, args, &mut |e| self.term(e)).and_then(Result::ok).ok_or(Stop::NotFound(why)),
            None => crate::views::matrix_values::exact_singular(op, args, &mut |e| self.term(e)).unwrap_or_else(|| Err(Stop::NotFound(format!("記法 {op} はまだ厳密に計算できません")))),
        }
    }

    /// 右に並べた行列 $[A\mid b]$・$[A\mid I]$
    fn beside(&mut self, args: &[Expr]) -> Result<Term, Stop> {
        let wrong = || Stop::NotFound("[A ∣ b] には、行の数がそろった行列・ベクトルを並べてください".into());
        let mut parts: Vec<super::matrix::EMat> = Vec::new();
        for e in args {
            let unit = matches!(e, Expr::Var(n) if matches!(n.as_str(), "I" | "E") && !self.params.contains_key(n) && self.defs.get(n).is_none());
            parts.push(match parts.first() {
                Some(a) if unit => super::matrix::EMat::identity(a.rows),
                _ => super::matrix::EMat::of_term(&self.term(e)?).ok_or_else(wrong)?,
            });
        }
        let rows = parts.first().ok_or_else(wrong)?.rows;
        if parts.iter().any(|p| p.rows != rows) {
            return Err(wrong());
        }
        let a = (0..rows).flat_map(|i| parts.iter().flat_map(move |p| (0..p.cols).map(move |j| p.at(i, j).clone()))).collect();
        Ok(super::matrix::EMat { rows, cols: parts.iter().map(|p| p.cols).sum(), a }.into_term())
    }

    /// $\chi_A(t)$・$m_A(t)$（`least`）。t が行列なら、行列を入れた値（文書 37 の LN4）
    fn matrix_polynomial(&mut self, least: bool, a: &str, t: &Expr) -> Result<Term, Stop> {
        use super::matrix::{polynomial, EMat};
        let m = EMat::of_term(&self.term(&Expr::Var(a.into()))?).ok_or_else(|| Stop::NotFound(format!("{a} は行列ではありません")))?;
        let q = m.a.iter().map(|x| x.as_rat().cloned()).collect::<Option<Vec<_>>>().filter(|_| m.rows == m.cols).ok_or_else(|| Stop::NotFound("成分が有理数の正方行列の多項式だけ、厳密に計算します".into()))?;
        let rows: Vec<Vec<Rat>> = q.chunks(m.cols).map(<[Rat]>::to_vec).collect();
        let p = if least { super::matfun::minimal(&rows, &Budget::new(super::DEFAULT_WORK)) } else { super::eigen::char_poly(&rows) };
        let c: Vec<Term> = p.0.into_iter().map(Term::Num).collect();
        let t = self.term(t)?;
        match EMat::of_term(&t).filter(|m| m.cols > 1) {
            Some(m) => Ok(polynomial(&c, &m)?.into_term()),
            None => Ok(add(c.into_iter().enumerate().map(|(k, c)| mul(vec![c, pow(t.clone(), Term::int(k as i64))])).collect())),
        }
    }

    /// 行列の関数の値と、その条件の文（文書 37 の LN4）
    fn with_matrix_notes(&mut self, (v, n): (super::matfun::Answer, usize)) -> Term {
        self.matrix_function = true;
        for note in v.notes {
            if !self.matrix_notes.contains(&note) {
                self.matrix_notes.push(note);
            }
        }
        super::matrix::EMat { rows: n, cols: n, a: v.items }.into_term()
    }

    pub fn term(&mut self, e: &Expr) -> Result<Term, Stop> {
        if exhausted() {
            return Err(Stop::TimeUp);
        }
        // 番号の付いた数の族の値 G_{12}
        if let Expr::Index { name, index } = e {
            if self.defs.views.get(name).is_some() && self.defs.seq(name).is_none() {
                if let Some(body) = crate::views::index_rows::written_at(&mut crate::expand::Expander::new(self.defs, self.params), name, index) {
                    return self.term(&body);
                }
            }
        }
        let t = match e {
            Expr::Num(v) => {
                if v.fract() != 0.0 {
                    self.decimal = true;
                    self.literal_decimal = true;
                }
                if self.as_written {
                    if let Some(found) = self.defs.digits.get(&v.abs().to_bits()) {
                        let q = found.clone().ok_or_else(|| Stop::NotFound("同じ近似値になる違う数があり、どちらか分かりません".into()))?;
                        return Ok(Term::Num(if *v < 0.0 { -q } else { q }));
                    }
                }
                self.rounded |= crate::belongs::is_rounded(*v);
                if v.is_infinite() {
                    return Err(Stop::NotFound("∞ を含む式はまだ厳密に計算できません".into()));
                }
                // 2^53 以上の整数の字句は、f64 になった時点で下の桁が丸められているかもしれない（字句の文字は構文木に残らない）
                if v.fract() == 0.0 && v.abs() >= 9007199254740992.0 {
                    return Err(Stop::NotFound("16 桁を超える整数の字句は厳密に扱えません（2^60+1 のように式で書いてください）".into()));
                }
                Term::Num(num::rat_of_literal(*v).ok_or_else(|| Stop::NotFound("数が有限ではありません".into()))?)
            }
            Expr::Const(Constant::Pi) => Term::Atom(Atom::Pi),
            Expr::Const(Constant::E) => Term::Atom(Atom::E),
            Expr::Const(Constant::I) => Term::Atom(Atom::I),
            Expr::Const(Constant::EulerGamma) => Term::Atom(Atom::EulerGamma),
            Expr::Const(Constant::Catalan) => Term::Atom(Atom::Catalan),
            Expr::Var(name) => self.var(name)?,
            Expr::Neg(a) => match self.term(a)? {
                // −X⁻¹HX⁻¹ は、成分ごとに
                Term::Matrix(r, c, v) => Term::Matrix(r, c, v.into_iter().map(neg).collect()),
                t => neg(t),
            },
            Expr::Bin(BinOp::Mul, a, b) if matches!(&**a, Expr::Op { op, args } if crate::views::walsh::FUNCTIONS.contains(&op.as_str()) && args.len() == 1) => {
                let Expr::Op { op, args } = &**a else { return Err(Stop::NotFound("内部エラー: 命令の形".into())) };
                self.walsh_form(op, args, Some(b))?
            }
            // 随伴 A^*・A^†（文書 37 の LN9）と、行列の後ろの転置 ^T
            Expr::Bin(BinOp::Pow, a, b) if matches!(&**b, Expr::Var(t) if matches!(t.as_str(), "∗" | "†") || t == "T" && !crate::expand::is_defined("T") && !self.params.contains_key("T")) => {
                let x = self.term(a)?;
                let turned = !matches!(&**b, Expr::Var(t) if t == "T");
                match super::matrix::EMat::of_term(&x) {
                    Some(m) if turned => conjugated(&m.transpose()).into_term(),
                    Some(m) => m.transpose().into_term(),
                    // 数の共役 z^*
                    None if turned && x.is_number() => call(crate::functions::Func::Conj, vec![x]),
                    None => return Err(Stop::NotFound("転置は、行列・ベクトルに付けてください".into())),
                }
            }
            Expr::Bin(op, a, b) => {
                let x = self.term(a)?;
                let y = match (op, crate::expand::linalg::stood(b)) {
                    // M(1, 2)^T: 縦のベクトルを横に書いたもの（展開の段と同じ読み）
                    (BinOp::Mul, Some(t @ Expr::Tuple(v))) if matches!(&x, Term::Matrix(_, c, _) if *c == v.len()) => self.term(t)?,
                    _ => self.term(b)?,
                };
                let (x, y) = leveled(*op, x, y);
                if let Some(t) = matrix_function(*op, b, &x, &y)? {
                    return Ok(self.with_matrix_notes(t));
                }
                if let Some(t) = linear_bin(*op, &x, &y)? {
                    return Ok(t);
                }
                match op {
                    BinOp::Add => add(vec![x, y]),
                    BinOp::Sub => sub(x, y),
                    BinOp::Mul => mul(vec![x, y]),
                    BinOp::Div => {
                        if y.is_zero() {
                            return Err(Stop::NotFound("0 で割っています".into()));
                        }
                        div(x, y)
                    }
                    BinOp::Pow => pow(x, y),
                }
            }
            Expr::Call(f, args) => {
                if *f == crate::functions::Func::Ln {
                    self.uses_ln = true;
                }
                if let (crate::functions::Func::Mod, [Expr::Bin(BinOp::Pow, base, exp), m]) = (*f, args.as_slice()) {
                    if let Some(t) = self.mod_power(base, exp, m)? {
                        return Ok(t);
                    }
                }
                // 場合分けは、条件の符号が厳密に決まるときだけ、選ばれた場合の式へ進む（選ばれない場合は 0 で割る式でもよい）
                if let (crate::functions::Func::Piece, Some(chosen)) = (*f, self.chosen_piece(args)) {
                    return self.term(chosen);
                }
                // max の中の −∞・min の中の +∞ に決まる場合分け（触れない弧）は、値に関わらない
                if let crate::functions::Func::Max | crate::functions::Func::Min = f {
                    let idle = if *f == crate::functions::Func::Max { f64::NEG_INFINITY } else { f64::INFINITY };
                    let kept: Vec<Expr> = args
                        .iter()
                        .filter(|a| !matches!(a, Expr::Call(crate::functions::Func::Piece, v) if self.chosen_piece(v) == Some(&Expr::Num(idle))))
                        .cloned()
                        .collect();
                    if !kept.is_empty() && kept.len() < args.len() {
                        return self.term(&if kept.len() == 1 { kept[0].clone() } else { Expr::Call(*f, kept) });
                    }
                }
                let written = args.first();
                let args = args.iter().map(|a| self.term(a)).collect::<Result<Vec<_>, _>>()?;
                if let (Some(m), Some(w), Some(kind)) = (args.first().and_then(super::matrix::EMat::of_term).filter(|m| m.cols > 1 && args.len() == 1), written, super::matfun::MatFn::of(*f)) {
                    if kind != super::matfun::MatFn::Exp || has_letter(w, &m) {
                        let v = super::matfun::apply(&kind, &m, &Budget::new(super::DEFAULT_WORK))?;
                        return Ok(self.with_matrix_notes((v, m.rows)));
                    }
                }
                if let (crate::functions::Func::Exp, Some(m)) = (*f, args.first().and_then(super::matrix::EMat::of_term).filter(|m| m.cols > 1)) {
                    return Ok(super::matrix::exponential(&m)?.into_term());
                }
                if let (crate::functions::Func::Conj, Some(m)) = (*f, args.first().and_then(super::matrix::EMat::of_term)) {
                    return Ok(conjugated(&m).into_term());
                }
                // B(p, q) = Γ(p)Γ(q)/Γ(p + q)（正の有理数のとき）
                if let (crate::functions::Func::Beta, [p, q]) = (*f, args.as_slice()) {
                    if [p, q].iter().all(|t| t.as_rat().is_some_and(|r| super::num::sign(r) > 0)) {
                        let gamma = |t: Term| call(crate::functions::Func::Gamma, vec![t]);
                        return Ok(mul(vec![gamma(p.clone()), gamma(q.clone()), pow(gamma(add(vec![p.clone(), q.clone()])), Term::int(-1))]));
                    }
                }
                // 床・天井・四捨五入 ⌊v⌋ は成分ごと
                if let (crate::functions::Func::Floor | crate::functions::Func::Ceil | crate::functions::Func::Round, [v]) = (*f, args.as_slice()) {
                    if let Some(m) = super::matrix::EMat::of_term(v) {
                        self.beyond_f64 |= m.a.iter().any(beyond_f64);
                        self.on_step |= m.a.iter().any(lands_on_integer);
                        return Ok(super::matrix::EMat { rows: m.rows, cols: m.cols, a: m.a.into_iter().map(|x| call(*f, vec![x])).collect() }.into_term());
                    }
                }
                // 積分の中の、実数の文字 t の式の共役・実部・虚部（経路 z(t) の上の ∫ z̄ dz）
                if let (crate::functions::Func::Conj | crate::functions::Func::Re | crate::functions::Func::Im, [z]) = (*f, args.as_slice()) {
                    if let Some(w) = Some(z).filter(|z| !z.is_number()).and_then(|z| super::assume::conjugate(z, &self.assume)) {
                        let half = Term::rat(1, 2);
                        return Ok(match f {
                            crate::functions::Func::Conj => w,
                            crate::functions::Func::Re => mul(vec![half, add(vec![z.clone(), w])]),
                            _ => mul(vec![half, neg(Term::Atom(Atom::I)), add(vec![z.clone(), neg(w)])]),
                        });
                    }
                }
                // 次数の決まった直交多項式・球面調和関数は、多項式に開く
                if let Some(t) = super::orthogonal::open(*f, &args) {
                    return Ok(t);
                }
                if jumps_on_integers(*f) && args.iter().any(beyond_f64) {
                    self.beyond_f64 = true;
                }
                if jumps_on_integers(*f) && args.iter().any(lands_on_integer) {
                    self.on_step = true;
                }
                // ベクトルの大きさ |(1,2)-(4,6)|（文書 29 の点の引数）
                if let (crate::functions::Func::Abs, Some(v)) = (*f, args.first().and_then(super::matrix::EMat::of_term).filter(|m| m.rows == 1 || m.cols == 1)) {
                    return length(&v.a);
                }
                call(*f, args)
            }
            Expr::Tuple(items) => Term::Tuple(items.iter().map(|a| self.term(a)).collect::<Result<_, _>>()?),
            Expr::List(items, ..) => {
                let items = items.iter().map(|a| self.term(a)).collect::<Result<Vec<_>, _>>()?;
                // 交換子 [A, B]（文書 37 の LN1）
                let square = |t: &Term| super::matrix::EMat::of_term(t).filter(|m| m.cols > 1 && m.rows == m.cols);
                match items.as_slice() {
                    [a, b] if square(a).zip(square(b)).is_some_and(|(a, b)| a.rows == b.rows) => {
                        let (ab, ba) = (linear_bin(BinOp::Mul, a, b)?, linear_bin(BinOp::Mul, b, a)?);
                        ab.zip(ba).and_then(|(x, y)| linear_bin(BinOp::Sub, &x, &y).transpose()).ok_or_else(|| Stop::NotFound("交換子の形".into()))??
                    }
                    _ => Term::List(items),
                }
            }
            // クロネッカー積・直和・クロネッカー積の累乗（文書 37 の LN1）
            Expr::Op { op, args } if args.len() == 2 && matches!(op.as_str(), crate::parser::KRONECKER | crate::parser::DIRECT_SUM | crate::parser::KRONECKER_POWER) => {
                use super::matrix::{self as m, EMat};
                let (a, b) = (self.term(&args[0])?, self.term(&args[1])?);
                let (x, y) = (EMat::of_term(&a), EMat::of_term(&b));
                let block = |m: Option<EMat>, t: &Term| m.unwrap_or(EMat { rows: 1, cols: 1, a: vec![t.clone()] });
                let made = match (op.as_str(), x, y) {
                    (crate::parser::KRONECKER, None, None) => None,
                    (crate::parser::KRONECKER, x, y) => Some(m::kronecker(&block(x, &a), &block(y, &b))?),
                    (crate::parser::DIRECT_SUM, x, y) => Some(m::direct_sum(&block(x, &a), &block(y, &b))?),
                    (_, Some(x), None) => {
                        let n = b.as_rat().and_then(num::as_int).and_then(|n| usize::try_from(&n).ok()).filter(|n| (1..=8).contains(n));
                        let n = n.ok_or_else(|| Stop::NotFound("⊗ の累乗の指数は、1 以上の整数にしてください".into()))?;
                        Some((1..n).try_fold(x.clone(), |out, _| m::kronecker(&out, &x))?)
                    }
                    _ => None,
                };
                made.ok_or_else(|| Stop::NotFound("⊗ は行列どうしで使えます".into()))?.into_term()
            }
            // 成分ごとの積 A ∘ B
            Expr::Op { op, args } if op == "compose" && args.len() == 2 && args.iter().all(crate::views::matrix_language::may_be_matrix) => {
                let (a, b) = (self.term(&args[0])?, self.term(&args[1])?);
                match (super::matrix::EMat::of_term(&a), super::matrix::EMat::of_term(&b)) {
                    (Some(a), Some(b)) => super::matrix::entrywise(&a, &b)?.into_term(),
                    _ => return Err(Stop::NotFound("記法 compose はまだ厳密に計算できません".into())),
                }
            }
            Expr::Apply { name, primes, args } => self.apply(name, *primes, args)?,
            // 次元が文字の箱の上の積分は、1 変数の積分の式に分けてから
            Expr::Binder { op, var, args, body } if op == crate::expand::boxes::BOX => {
                let e = crate::expand::boxes::separated(&mut crate::expand::Expander::new(self.defs, self.params), var, args, body, true).map_err(Stop::NotFound)?;
                self.term(&e)?
            }
            // 積の積分（文書 41 の CG6）
            Expr::Binder { op, var, args, body } if crate::views::product_integral::is_name(op) => crate::views::product_integral::closed::exact(self, op, var, args, body)?,
            // 上積分・全変動・スティルチェス積分など（文書 28 の RL4b）は ∫ と数の式に、集合の大きさ μ(A)・|A|・外容積（RL2）は端・密度・重みの式に直してから
            Expr::Binder { op, var, args, body } if crate::views::has(op) => {
                let args: Vec<Expr> = std::iter::once(Expr::Var(var.clone())).chain(args.iter().cloned()).chain([(**body).clone()]).collect();
                self.view_form(op, &args)?
            }
            // 単位ベクトル e_i・全部の成分が 1 のベクトル
            Expr::Op { op, args } if op == "unitvec" && args.len() == 2 || op == "onesvec" && args.len() == 1 => {
                let whole = |t: Term| t.as_rat().and_then(num::as_int).and_then(|n| usize::try_from(&n).ok());
                let at = args.iter().map(|a| self.term(a).map(whole)).collect::<Result<Option<Vec<_>>, _>>()?;
                let one = |k: bool| Term::int(k.into());
                Term::Tuple(match at.as_deref() {
                    Some([i, n]) if (1..=*n).contains(i) && *n <= 1000 => (1..=*n).map(|k| one(k == *i)).collect(),
                    Some([n]) if (1..=1000).contains(n) => vec![one(true); *n],
                    _ => return Err(Stop::NotFound("ベクトルの番号か次元が決まりません".into())),
                })
            }
            Expr::Op { op, args } if crate::views::has(op) => self.view_form(op, args)?,
            // 数のベクトルの外積（u∧v も。文書 36 の RG2）: 平面は符号つきの面積、空間は 3 成分。数どうしは積
            Expr::Op { op, args } if op == "cross" && args.len() == 2 => {
                let (u, v) = (self.term(&args[0])?, self.term(&args[1])?);
                let two = |a: &Term, b: &Term, c: &Term, d: &Term| super::term::sub(mul(vec![a.clone(), d.clone()]), mul(vec![b.clone(), c.clone()]));
                match (&u, &v) {
                    (Term::Tuple(a), Term::Tuple(b)) => match (a.as_slice(), b.as_slice()) {
                        ([a, b], [c, d]) => two(a, b, c, d),
                        ([a, b, c], [d, e, f]) => Term::Tuple(vec![two(b, c, e, f), two(c, a, f, d), two(a, b, d, e)]),
                        _ => return Err(Stop::NotFound("外積は、2 成分どうしか 3 成分どうしのベクトルで使えます".into())),
                    },
                    _ if u.is_number() && v.is_number() => mul(vec![u, v]),
                    _ => return Err(Stop::NotFound("記法 cross はまだ厳密に計算できません".into())),
                }
            }
            Expr::Op { op, args } if op == "cases" => self.chosen_case(args)?,
            Expr::Op { op, args } if op == crate::parser::INDEXED && matches!(args.as_slice(), [Expr::Var(m), Expr::Var(a), _] if crate::views::matrix_functions::named(&format!("{m}_{a}")).is_some()) => {
                let [_, Expr::Var(a), t] = args.as_slice() else { return Err(Stop::NotFound("内部エラー: 番号つきの呼び出しの形".into())) };
                self.matrix_polynomial(true, a, t)?
            }
            // 番号つきの関数の値 f_3(2)（$f_k(x)=x+k$）: 描く道と同じ読みで式に開く。小数で計算した答えが混ざれば、厳密値とは言わない
            Expr::Op { op, .. } if op == crate::parser::INDEXED => {
                let unknown = || Stop::NotFound(format!("記法 {op} はまだ厳密に計算できません"));
                // Σ・Π の番号に入れた数は、開く前に入れる（$\sum_{a=1}^3f_{a,1}(2)$）。文字のままの番号は、開いた後の式に残る
                let filled = e.substitute(&|n: &str| match self.lookup(n) {
                    Some(Term::Num(q)) => Some(crate::views::recursion::limit::num(&q).expr()),
                    _ => None,
                });
                let e = &filled;
                let opened = match crate::views::claimed_value(&mut crate::expand::Expander::new(&self.defs, &self.params), e) {
                    Ok(Some(crate::expand::Val::S(v))) if !rounded_numbers(&v) => v,
                    _ => return Err(unknown()),
                };
                if opened == *e {
                    return Err(unknown());
                }
                self.term(&opened)?
            }
            // 式で解けない写像の値（文書 13 の RL9・文書 36 の RG5）: 多項式の、範囲の中のただ 1 つの根が有理数のとき
            Expr::Binder { op, var, args, body } if op == crate::relation::implicit::OP || op == crate::relation::implicit::TEXT => self.only_root(var, args, body)?,
            // T_7(x)・φ(n)・σ_2(n)（特殊関数・数論の関数の書き方）は、描く道と同じ読み分けをしてから
            Expr::Op { op, args } if op == crate::parser::SUBCALL => {
                let e = crate::expand::Expander::new(self.defs, self.params).sub_call(args).map_err(Stop::NotFound)?;
                self.term(&e)?
            }
            // Σ (tA)^k/k!・Σ A^k・lim (I + A/n)^n（行列の関数の式に）
            Expr::Binder { op, var, args, body } if matches!(op.as_str(), "sum" | "lim" | "seqlim") && !self.replaced(body) && crate::views::matrix_series::closed(op, var, args, body, self.params).is_some() => {
                let e = crate::views::matrix_series::closed(op, var, args, body, self.params).unwrap_or(Expr::Num(0.0));
                self.term(&e)?
            }
            // Σ A^n/n! は e^A
            Expr::Binder { op, var, args, body } if op == "sum" && crate::views::matrix_language::may_be_matrix(body) && exponential_series(var, args, body).is_some() => {
                let a = exponential_series(var, args, body).cloned().unwrap_or(Expr::Num(0.0));
                match self.term(&a)? {
                    t @ Term::Matrix(..) => super::matrix::exponential(&super::matrix::EMat::of_term(&t).ok_or_else(|| Stop::NotFound("行列の形".into()))?)?.into_term(),
                    _ => return Err(Stop::NotFound("行列の級数の形".into())),
                }
            }
            // 行列・ベクトルの和と積 Σ A^k・Π M_j（文書 37 の LN1）は、1 つずつ足す・左から掛ける
            // Σ_kλ_k(M)・Π_kσ_k(M) は、番号に数を入れてから
            Expr::Binder { op, var, args, body } if matches!(op.as_str(), "sum" | "prod") && crate::views::tensor_uses::spectral(body, var) => {
                let (lo, hi) = self.whole_range(args).ok_or_else(|| Stop::NotFound("固有値の番号の範囲が整数に決まりません".into()))?;
                let mut parts = Vec::new();
                for k in lo..=hi {
                    let put = Expr::Num(k as f64);
                    parts.push(self.term(&body.substitute(&|v: &str| (v == var).then(|| put.clone())))?);
                }
                if op == "sum" { add(parts) } else { mul(parts) }
            }
            Expr::Binder { op, var, args, body } if matches!(op.as_str(), "sum" | "prod") && args.len() == 2 && (crate::views::matrix_language::may_be_matrix(body) || self.vector_items(body)) && self.folds(var, args, body) => {
                self.matrix_fold(op == "sum", var, args, body)?
            }
            // 名前で呼んだ関数の中の δ（f(t) = δ(t² − 4)）は、開いて根ごとの重みに（文書 41 の CG1）
            Expr::Binder { op, var, args, body } if op == "int" && crate::expand::hides_dirac(body) => match crate::views::measure::spikes::exact(var, args, body, self.params) {
                Some(e) => self.term(&e)?,
                None => return Err(Stop::NotFound("δ を含む関数の積分は、まだ厳密に計算できません".into())),
            },
            // 漸化式の番号ごとの条件（z_n ≦ 2）は、番号を進めながら分数で
            Expr::Binder { op, args, body, .. } if op == crate::orbit::OP => crate::orbit::exact(self, args, body)?,
            Expr::Binder { op, var, args, body } => match handler(op) {
                Some(h) => match self.layered(op, var, args, body).unwrap_or_else(|| h(self, var, args, body)) {
                    // 𝟏_ℚ を使う積分は、測度 0 の点を除いた式で（文書 28 の D3）
                    Err(Stop::NotFound(why)) if op == "int" => match crate::views::measure::lebesgue::exact_integral(var, args, body, self.params).or_else(|| crate::views::measure::spikes::exact(var, args, body, self.params)) {
                        Some(e) => self.term(&e)?,
                        None => return Err(Stop::NotFound(why)),
                    },
                    r => r?,
                },
                None => return Err(Stop::NotFound(format!("記法 {op} はまだ厳密に計算できません"))),
            },
            Expr::Op { op, args } if op == "at" => self.at(args)?,
            Expr::Op { op, args } if op == "taylor" => crate::expansion::exact(self, args)?,
            Expr::Op { op, args } if matches!(op.as_str(), "ddir" | "dirv") && args.len() == 2 => self.directional(&args[0], &args[1], op == "ddir")?,
            // 回数が文字の導関数 f^{(k)}(a)（Σ の中の k）
            Expr::Op { op, args } if op == crate::parser::ORDERED_DERIVATIVE => {
                let [Expr::Apply { name, args: at, .. }, order] = args.as_slice() else { return Err(Stop::NotFound("導関数の形".into())) };
                let k = self.integer(order, "微分の回数")?;
                let k = (0..=64u8).find(|n| k == Int::from(*n)).ok_or_else(|| Stop::NotFound("微分の回数が大きすぎます".into()))?;
                self.apply(name, k, at)?
            }
            // 範囲の上の積分: 複素の経路積分（d_z。文書 8 の CF0）と、重積分・線積分・面積分（文書 8 の IG3）
            Expr::Op { op, args } if op == "intset" && matches!(args.last(), Some(Expr::Tuple(_) | Expr::Matrix { .. })) && !args.iter().any(|a| matches!(a, Expr::Op { op, .. } if op == "mode:vec")) => {
                // 値がベクトル・行列なら、成分ごとに（文書 41 の CG6）
                let (rows, cols, items) = match args.last() {
                    Some(Expr::Matrix { rows, cols, items }) => (*rows, *cols, items),
                    Some(Expr::Tuple(items)) => (items.len(), 1, items),
                    _ => return Err(Stop::NotFound("内部エラー: 積分の形".into())),
                };
                let a = items.iter().map(|u| if matches!(u, Expr::Num(v) if *v == 0.0) { Ok(Term::zero()) } else {
                    let one: Vec<Expr> = args[..args.len() - 1].iter().cloned().chain([u.clone()]).collect();
                    self.term(&Expr::Op { op: op.clone(), args: one })
                }).collect::<Result<Vec<_>, _>>()?;
                super::matrix::EMat { rows, cols, a }.into_term()
            }
            Expr::Op { op, args } if op == "intset" => {
                if let Some(value) = self.path_integral(args)? {
                    value
                } else if let Some(form) = crate::views::measure::exact_form(op, args, self.params) {
                    // 測度 μ での積分・数直線の集合の上の積分（文書 28 の RL5）
                    self.term(&form.map_err(Stop::NotFound)?)?
                } else {
                    super::multiple::region(self, args)?
                }
            }
            // 単位球の上の ‖Av‖ の上限・下限（作用素ノルム。文書 33 の TS3）は、特異値の式に
            // ほかの上限・下限・最大・最小は、正確に決まるときだけ（文書 33 の TI13）
            Expr::Op { op, args } if crate::parser::ORDER_VALUES.contains(&op.as_str()) => match crate::views::subspaces::values::exact_extreme(op, args, self.params).filter(|_| !self.framed(args)) {
                Some(form) => self.term(&form.map_err(Stop::NotFound)?)?,
                None => {
                    // 番号ごとの項を並べれば決まるもの（$\max_{i}v_i$）は、並べた式で
                    let e = if crate::value_logic::index_extremes::listing(args) { crate::value_logic::extent::listed(op, args, self.params) } else { None }.or_else(|| crate::relation::order::exact_value(op, args, self.params)).or_else(|| crate::value_logic::extent::listed(op, args, self.params)).ok_or_else(|| Stop::NotFound("この集合の上限・下限の正確な値は、式からは決まりません".into()))?;
                    // 照らし合わせの相手は、探して詰めた値
                    self.analytic = true;
                    self.term(&e)?
                }
            },
            // 零空間・像の次元
            Expr::Op { op, args } if op == "dim" && matches!(args.as_slice(), [Expr::Op { op, args }] if matches!(op.as_str(), "ker" | "im") && args.len() == 1) => {
                let [Expr::Op { op: of, args }] = args.as_slice() else { return Err(Stop::NotFound("内部エラー: dim の形".into())) };
                let m = super::matrix::EMat::of_term(&self.term(&args[0])?).filter(|m| m.a.iter().all(Term::is_number)).ok_or_else(|| Stop::NotFound("次元を求める行列の成分は、数にしてください".into()))?;
                let rank = super::matrix::rank(&m);
                Term::int(if of == "ker" { m.cols - rank } else { rank } as i64)
            }
            Expr::Op { op, args } if matches!(op.as_str(), "det" | "tr" | "inv" | "transpose" | "rank" | "norm" | "dot") => self.matrix_op(op, args)?,
            Expr::Matrix { rows, cols, items } => {
                // 大きさを周りから決める I・O（ブロック行列の中だけ。文書 35 の DT2）
                let word = |x: &Expr| if let Expr::Var(n) = x { matches!(n.as_str(), "I" | "E" | "O") && crate::views::matrix_words::free(n) && !self.framed(std::slice::from_ref(x)) } else { false };
                let words: Vec<bool> = items.iter().map(word).collect();
                // 時間のかかる成分（積分など）は、同じ式を 1 回だけ（対称なら半分）
                let mut known = std::collections::HashMap::new();
                let mut a = Vec::with_capacity(items.len());
                for (x, w) in items.iter().zip(&words) {
                    let key = (!*w && items.len() > 1 && crate::expand::slow_items::slow(x)).then(|| crate::expand::slow_items::key(x));
                    let v = match key.as_ref().and_then(|k| known.get(k)) {
                        Some(v) => Term::clone(v),
                        None if *w => Term::zero(),
                        None => self.term(x)?,
                    };
                    if let Some(k) = key {
                        known.entry(k).or_insert_with(|| v.clone());
                    }
                    a.push(v);
                }
                if a.iter().any(|t| super::matrix::EMat::of_term(t).is_some()) {
                    let unit: Vec<bool> = items.iter().zip(&words).map(|(x, w)| *w && *x != Expr::Var("O".into())).collect();
                    super::matrix::blocks(*rows, *cols, a, &unit, &|k| crate::views::matrix_words::exact_one(&items[k]))?.into_term()
                } else if let Some(k) = words.iter().position(|w| *w) {
                    self.term(&items[k])?
                } else {
                    super::matrix::EMat { rows: *rows, cols: *cols, a }.into_term()
                }
            }
            // 図形の命令（重心・垂心・垂線の足など。文書 33 の TI13）
            // 絡み数は整数（文書 33）
            Expr::Op { op, args } if op == "lk" => Term::int(crate::tube::link_value(args, self.params).map_err(Stop::NotFound)?),
            // 等式の曲線の交点（点の並び。文書 33）
            Expr::Op { op, args } if op == "meet" && args.iter().any(|a| matches!(a, Expr::Op { op, .. } if op.starts_with("rel:"))) => super::figures::meet(self, args)?,
            Expr::Op { op, args } if crate::expand::geometry::is_name(op) || op == "angle" && args.len() == 3 => self.geometry(op, args)?,
            Expr::Op { op, args } if matches!(op.as_str(), "grad" | "div" | "rot" | "curl" | "lap") && args.len() == 1 => self.vector_operator(op, &args[0])?,
            // 集合の上の Σ・Π（文書 19 の EL14）
            Expr::Op { op, args } if op == "sumset" || op == "prodset" => self.set_sum_or_prod(op == "sumset", args)?,
            // 入れ子の … の書き直し（文書 19 の EL3）は数列の極限の中身だけ（厳密値は `seqlimit_handler` から。EL5）
            Expr::Op { op, .. } if op == crate::nest::OP => return Err(Stop::NotFound("入れ子の … の厳密値は求められません".into())),
            Expr::Op { op, .. } => return Err(Stop::NotFound(format!("記法 {op} はまだ厳密に計算できません"))),
            Expr::Index { name, index } if self.defs.seq(name).is_some() => return self.sequence(name, index),
            Expr::Index { name, index } if self.is_matrix(name, index) => return self.entry(name, index),
            Expr::Index { name, index } if matches!(name.as_str(), "I" | "E" | "O") && crate::views::matrix_words::free(name) => {
                let mut whole = |k: &Expr| self.term(k).ok().and_then(|t| t.as_rat().and_then(super::num::as_int)).and_then(|k| i64::try_from(&k).ok()).ok_or_else(|| "行列の大きさが整数に決まりません".to_string());
                let made = crate::views::matrix_words::indexed(name, index, &mut whole).ok_or_else(|| Stop::NotFound(format!("{name} の添字の書き方が違います")))?;
                return self.term(&made.map_err(Stop::NotFound)?);
            }
            // 番号の付いた名前を 1 つずつ決めた並び M_1, M_2 の M_j（文書 37 の LN1）
            Expr::Index { name, index } if self.defs.get(name).is_none() && (["0", "1", "2"].iter().any(|k| self.defs.get(&format!("{name}{k}")).is_some()) || crate::expand::has_numbered(name, self.params)) => {
                let k = self.term(index)?.as_rat().and_then(num::as_int).ok_or_else(|| Stop::NotFound(format!("{name} の番号が整数に決まりません")))?;
                let one = i64::try_from(&k).map_or_else(|_| format!("{name}{k}"), |k| crate::expand::term_name(name, k));
                if self.defs.get(&one).is_none() && !self.is_slider(&one) {
                    return Err(Stop::NotFound(format!("{name}_{k} を決めた行がありません")));
                }
                self.term(&Expr::Var(one))?
            }
            Expr::Index { name, index } if matches!(**index, Expr::Num(k) if k >= 1.0 && k.fract() == 0.0) => {
                let Expr::Num(k) = **index else { unreachable!() };
                return self.component(name, k as usize)?.ok_or_else(|| Stop::NotFound(format!("{name} の成分はまだ厳密に計算できません")));
            }
            Expr::Index { name, index } if matches!(self.defs.get(name), Some(Def::Value(_))) => {
                let k = if let Term::Num(r) = self.term(index)? { num::as_int(&r).and_then(|n| usize::try_from(n).ok()) } else { None };
                let part = if let Some(k) = k { self.component(name, k)? } else { None };
                return part.ok_or_else(|| Stop::NotFound(format!("{name} の成分はまだ厳密に計算できません")));
            }
            other => return Err(Stop::NotFound(format!("この書き方はまだ厳密に計算できません（{}）", short(other)))),
        };
        if t.size() > 100_000 {
            return Err(Stop::NotFound("式が大きすぎます".into()));
        }
        if t.has_division_by_zero() {
            return Err(Stop::NotFound("0 で割っています".into()));
        }
        if exhausted() {
            return Err(Stop::TimeUp);
        }
        Ok(t)
    }

    /// 場合分け [`crate::functions::piece_index`] で選ばれる値の式。数だけの条件の符号が、どれも厳密に決まるときだけ
    fn chosen_piece<'e>(&mut self, args: &'e [Expr]) -> Option<&'e Expr> {
        // 条件の余裕の小数（10⁻⁹）は、選んだ値の正確さに関わらない
        let decimal = (self.decimal, self.literal_decimal);
        let chosen = self.piece_by_signs(args);
        (self.decimal, self.literal_decimal) = decimal;
        chosen
    }

    fn piece_by_signs<'e>(&mut self, args: &'e [Expr]) -> Option<&'e Expr> {
        let whole = |e: &Expr| if let Expr::Num(v) = e { Some(*v as usize) } else { None };
        let mut pos = 0;
        while pos + 2 < args.len() {
            let (k, strict) = (whole(&args[pos])?, whole(&args[pos + 1])?);
            let value = args.get(pos + 2 + k)?;
            let mut holds = true;
            for (j, cond) in args[pos + 2..pos + 2 + k].iter().enumerate() {
                let cond = self.term(cond).ok()?;
                let sign = if cond.is_number() { super::extremum::sign(&cond)? } else { self.near_sign(&cond, self.near.len())? };
                holds &= sign > 0 || (sign == 0 && strict >> j & 1 == 0);
            }
            if holds {
                return Some(value);
            }
            pos += 3 + k;
        }
        None
    }

    /// $a^e \bmod m$ を、$a^e$ を作らずに計算する（$a$・$e$・$m$ が整数で $e \ge 0$ のとき。結果は今の道と同じく $m$ と同じ符号）
    fn mod_power(&mut self, base: &Expr, exp: &Expr, m: &Expr) -> Result<Option<Term>, Stop> {
        let (a, e, m) = (self.term(base)?, self.term(exp)?, self.term(m)?);
        let int = |t: &Term| t.as_rat().and_then(num::as_int);
        let (Some(a), Some(e), Some(m)) = (int(&a), int(&e), int(&m)) else { return Ok(None) };
        if e < Int::ZERO || m.is_zero() {
            return Ok(None);
        }
        let bits = e.clone() * Int::from(a.clone().unsigned_abs().bit_len().max(1));
        if bits > Int::from(53) || m.clone().unsigned_abs().bit_len() > 53 {
            self.beyond_f64 = true;
        }
        let am = m.clone().abs();
        let mut r = num::mod_pow(&a, &e.unsigned_abs(), &am);
        if m < Int::ZERO && !r.is_zero() {
            r += m;
        }
        Ok(Some(Term::Num(Rat::from(r))))
    }

    fn var(&mut self, name: &str) -> Result<Term, Stop> {
        if let Some(t) = self.lookup(name) {
            return Ok(t);
        }
        // 引数の無い定義（行列・ベクトル `A = ⟦…⟧`）は、その右辺（文書 8 の LA1。今の道の `Def::Value` と同じ）
        if let Some(Def::Value(body)) = self.defs.get(name).cloned() {
            if self.depth >= 32 {
                return Err(Stop::NotFound("定義の呼び出しが深すぎます".into()));
            }
            self.frames.push(Frame { vars: Vec::new(), barrier: true });
            self.depth += 1;
            // 右辺の中の転置・単位行列・1 のベクトルも（行の式と同じ。文書 37 の LN1）
            let opened = crate::views::matrix_rows::opened(&body, self.params);
            let r = self.term(opened.as_ref().unwrap_or(&body));
            self.depth -= 1;
            self.frames.pop();
            return r;
        }
        if self.keep_params && self.params.contains_key(name) {
            return Ok(Term::Sym(name.to_string()));
        }
        if let Some(t) = self.written_value(name) {
            return Ok(t);
        }
        if let Some(c) = self.params.get(name) {
            let re = num::rat_of_literal(c.re).ok_or_else(|| Stop::NotFound(format!("{name} の値が有限ではありません")))?;
            if c.re.fract() != 0.0 {
                self.decimal = true;
            }
            self.rounded |= crate::belongs::is_rounded(c.re) || crate::belongs::is_rounded(c.im);
            if c.im == 0.0 {
                return Ok(Term::Num(re));
            }
            let im = num::rat_of_literal(c.im).ok_or_else(|| Stop::NotFound(format!("{name} の値が有限ではありません")))?;
            return Ok(add(vec![Term::Num(re), mul(vec![Term::Num(im), Term::Atom(Atom::I)])]));
        }
        // 名前の付いた点の成分 A_1（字句では 1 つの名前 A1。今の道の `component_var` と同じ）
        if let Some((point, Ok(k))) = crate::expand::split_subscript(name).map(|(p, d)| (p, d.parse::<usize>())) {
            if let Some(t) = self.component(point, k)? {
                return Ok(t);
            }
            // 数列の項 m_17（字句では 1 つの名前 m17）
            if self.defs.seq(point).is_some() && self.defs.get(name).is_none() {
                return self.sequence(point, &Expr::Num(k as f64));
            }
        }
        let is_param_var = matches!(name, "t" | "u" | "v") || name.strip_prefix('t').is_some_and(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()));
        if crate::equation::coord_index(name).is_some() || is_param_var {
            // 座標と媒介変数は実数（計画の 2.9）。シートのほかの行が複素数・整数と決めていれば、その種類（letter_kinds.rs）
            if self.assume.get(name) == Props::NONE {
                match crate::letter_kinds::of(name) {
                    Some(crate::letter_kinds::Kind::Complex) => {}
                    Some(crate::letter_kinds::Kind::Integer) => {
                        self.assume.set(name, Props::INTEGER);
                    }
                    Some(crate::letter_kinds::Kind::Natural) => {
                        self.assume.set(name, Props::NATURAL);
                    }
                    _ => {
                        self.assume.set(name, Props::REAL);
                    }
                }
            }
            return Ok(Term::Sym(name.to_string()));
        }
        Err(Stop::NotFound(format!("変数 '{name}' はここでは使えません（パラメータとして定義してください）")))
    }

    /// スライダーの行に式で書いた値（[`set_written`]）。厳密に計算できない式なら None（小数の値を使う）
    fn written_value(&mut self, name: &str) -> Option<Term> {
        let e = written_expr(name, self.params)?;
        if self.depth >= 32 {
            return None;
        }
        let decimal = self.decimal;
        self.frames.push(Frame { vars: Vec::new(), barrier: true });
        self.depth += 1;
        let r = self.term(&e);
        self.depth -= 1;
        self.frames.pop();
        if r.is_err() {
            self.decimal = decimal;
        }
        r.ok()
    }

    /// 引数の無い定義の点・ベクトル `name` の `k` 番目の成分（1 から）
    fn component(&mut self, name: &str, k: usize) -> Result<Option<Term>, Stop> {
        if k == 0 || !matches!(self.defs.get(name), Some(Def::Value(_))) {
            return Ok(None);
        }
        let whole = self.var(name)?;
        // 点の並び P の k 番目の点 P_k
        if let Term::List(v) = &whole {
            return Ok(v.get(k - 1).cloned());
        }
        Ok(super::matrix::EMat::of_term(&whole).filter(|m| m.rows == 1 || m.cols == 1).and_then(|m| m.a.get(k - 1).cloned()))
    }

    /// 行列の成分の書き方か: 番号が 2 つか、書いた行列（行も列も 2 つ以上）
    fn is_matrix(&self, name: &str, index: &Expr) -> bool {
        let Some(Def::Value(e)) = self.defs.get(name) else { return false };
        matches!(index, Expr::Tuple(v) if v.len() == 2) || matches!(e, Expr::Matrix { rows, cols, .. } if *rows > 1 && *cols > 1)
    }

    /// 行列の成分 $A_{i,j}$・$A_{ij}$（字句では i と j の積。今の道の `component` と同じ読み。文書 35 の DT1）
    fn entry(&mut self, name: &str, index: &Expr) -> Result<Term, Stop> {
        let (i, j) = match index {
            Expr::Tuple(v) if v.len() == 2 => (&v[0], &v[1]),
            Expr::Bin(BinOp::Mul, a, b) => (&**a, &**b),
            _ => return Err(Stop::NotFound(format!("行列 {name} の成分は、行と列の番号で書いてください"))),
        };
        let (i, j) = (self.integer(i, "行の番号")?, self.integer(j, "列の番号")?);
        let whole;
        let (rows, cols) = match self.defs.get(name) {
            // 升が行列のブロック行列は、並べてから番号を数える
            Some(Def::Value(Expr::Matrix { rows, cols, items })) if !crate::expand::units::holds_blocks(items) => {
                whole = None;
                (rows, cols)
            }
            _ => {
                whole = super::matrix::EMat::of_term(&self.var(name)?);
                let Some(m) = &whole else { return Err(Stop::NotFound(format!("{name} は行列ではありません"))) };
                (&m.rows, &m.cols)
            }
        };
        let at = |k: &Int, n: usize| usize::try_from(k).ok().filter(|k| (1..=n).contains(k)).map(|k| k - 1);
        let (Some(i), Some(j)) = (at(&i, *rows), at(&j, *cols)) else { return Err(Stop::NotFound(format!("{name} に、その番号の成分はありません"))) };
        if let Some(m) = &whole {
            return Ok(m.at(i, j).clone());
        }
        // 書いた行列は、成分の式だけを計算する（項ごとに行列の全部を計算し直さない）
        let Some(Def::Value(Expr::Matrix { items, .. })) = self.defs.get(name) else { return Err(Stop::NotFound(format!("{name} は行列ではありません"))) };
        let e = items[i * cols + j].clone();
        self.term(&e)
    }

    /// 数列の項 `a_(k)`: 番号の式で決まる数列は、番号を入れる。漸化式は、番号が整数のときだけ、分かっている項から順に
    fn sequence(&mut self, name: &str, index: &Expr) -> Result<Term, Stop> {
        let at = self.term(index)?;
        let seq = self.defs.seq(name).cloned().ok_or_else(|| Stop::NotFound(format!("{name} は数列ではありません")))?;
        let unknown = || Stop::NotFound(format!("{name} の項はまだ厳密に計算できません"));
        let whole = if let Term::Num(r) = &at { num::as_int(r).and_then(|n| i64::try_from(n).ok()) } else { None };
        let given = |s: &Self, k: i64| s.params.contains_key(&format!("{name}{k}"));
        if let (Some((n, body)), false) = (seq.explicit(), whole.is_some_and(|k| given(self, k))) {
            return self.inside(name, n, at, body);
        }
        let k = whole.ok_or_else(unknown)?;
        // 自分自身を使わない場合分けの数列は、当てはまる場合の式
        if let (Some((n, body)), false) = (seq.by_cases(), given(self, k)) {
            return self.inside(name, n, at, body);
        }
        // 分かっている項（スライダーの初項・もう求めた項）まで戻って、そこから順に
        let known = |s: &Self, j: i64| given(s, j) || s.terms.get(name).is_some_and(|t| t.contains_key(&j));
        let mut from = k;
        while !known(self, from) && k - from < 200 && seq.rule_at(from).is_some_and(|r| r.3) {
            from -= 1;
        }
        for j in from..=k {
            if self.terms.get(name).is_some_and(|t| t.contains_key(&j)) {
                continue;
            }
            let t = if given(self, j) {
                self.var(&format!("{name}{j}"))?
            } else {
                let (n, at, body, _) = seq.rule_at(j).ok_or_else(unknown)?;
                self.inside(name, n, Term::Num(Rat::from(Int::from(at))), body)?
            };
            self.terms.entry(name.to_string()).or_default().insert(j, t);
        }
        self.terms.get(name).and_then(|t| t.get(&k)).cloned().ok_or_else(unknown)
    }

    /// 数列の右辺を、番号の文字 `n` を `at` として読む
    fn inside(&mut self, name: &str, n: &str, at: Term, body: &Expr) -> Result<Term, Stop> {
        if self.depth >= 32 {
            return Err(Stop::NotFound(format!("数列 {name} の計算が深すぎます")));
        }
        let body = self.apart(body, std::slice::from_ref(&at));
        self.frames.push(Frame { vars: vec![(n.to_string(), at)], barrier: true });
        self.depth += 1;
        let r = self.term(&body);
        self.depth -= 1;
        self.frames.pop();
        r
    }

    fn apply(&mut self, name: &str, primes: u8, args: &[Expr]) -> Result<Term, Stop> {
        if let (Some((least, a)), 0, [t]) = (crate::views::matrix_functions::named(name), primes, args) {
            return self.matrix_polynomial(least, a, t);
        }
        let opened = match self.defs.get(name).cloned() {
            Some(Def::Function { args, body }) => Some((args, body)),
            // 値が関数の、引数の無い定義 `h=f+g`・`h=f∘g`（文書 29）: 展開した中身の引数は #0, #1, …
            Some(Def::Value(_)) => match crate::expand::Expander::new(&self.defs, &self.params).def_value(name) {
                Ok(Some(crate::expand::Val::Fn { arity, body })) => Some(((0..arity).map(crate::expand::arg_name).collect(), body)),
                _ => None,
            },
            _ => None,
        };
        let Some((formal, body)) = opened else {
            // 行列と組の積 A(1,0)
            if let (0, Some(Def::Value(_)), Ok(whole)) = (primes, self.defs.get(name), self.var(name)) {
                let v = args.iter().map(|a| self.term(a)).collect::<Result<Vec<_>, _>>()?;
                let v = if let [Term::Tuple(v)] = v.as_slice() { v.clone() } else { v };
                if super::matrix::EMat::of_term(&whole).is_some_and(|m| m.cols > 1 && m.cols == v.len()) {
                    if let Some(t) = linear_bin(BinOp::Mul, &whole, &Term::Tuple(v))? {
                        return Ok(t);
                    }
                }
            }
            return Err(Stop::NotFound(format!("{name} はまだ厳密に計算できません")));
        };
        let written = body.clone();
        // 本体の tI − A・Aᵀ は、行列の節にしてから読む（文書 37 の LN4）
        let body = crate::views::matrix_rows::opened(&body, self.params).unwrap_or(body);
        if primes > 0 {
            // f′(a): 本体を仮引数で微分してから入れる（引数 1 つの関数だけ。文書 8 の DF0）
            let ([f0], [a0]) = (formal.as_slice(), args) else { return Err(Stop::NotFound("引数が 1 つでない関数の f′ はまだ厳密に計算できません".into())) };
            if self.depth >= 32 {
                return Err(Stop::NotFound("定義の呼び出しが深すぎます".into()));
            }
            let value = self.term(a0)?;
            let var = "#d";
            self.frames.push(Frame { vars: vec![(f0.clone(), Term::Sym(var.into()))], barrier: true });
            self.depth += 1;
            self.near.push((var.into(), Nearby::Is(value.clone())));
            let b = self.term(&body);
            self.near.pop();
            self.depth -= 1;
            self.frames.pop();
            // 文字のままでは閉じない級数の f′(a) は、項ごとの微分で
            if matches!(b, Err(Stop::NotFound(_))) {
                self.frames.push(Frame { vars: Vec::new(), barrier: true });
                self.depth += 1;
                let r = differentiated_series(self, f0, u32::from(primes), &body, &value);
                self.depth -= 1;
                self.frames.pop();
                if let Some(r) = r {
                    self.analytic = true;
                    return r;
                }
            }
            let mut d = b?;
            for _ in 0..primes {
                d = super::diff::diff(&d, var)?;
            }
            self.analytic = true;
            if super::diff::complex_abs_at(&d, var, &value) {
                return Err(Stop::NotFound(COMPLEX_ABS.into()));
            }
            return super::diff::subst_checked(&d, var, &value).map_err(|()| Stop::NotFound("0 で割っています".into()));
        }
        // 多項式 p(t) に行列を入れた p(A)（文書 37 の LN4）
        if let ([t], [a], true) = (formal.as_slice(), args, self.depth < 32) {
            if crate::views::matrix_functions::takes_matrix_as_polynomial(&written, t) {
                if let Some(m) = super::matrix::EMat::of_term(&self.term(a)?).filter(|m| m.cols > 1) {
                    const HELD: &str = "#p";
                    self.frames.push(Frame { vars: vec![(t.clone(), Term::Sym(HELD.into()))], barrier: true });
                    self.depth += 1;
                    let p = self.term(&body);
                    self.depth -= 1;
                    self.frames.pop();
                    let c = super::solve::poly_in(&super::commands::expand(&p?), HELD).ok_or_else(|| Stop::NotFound(format!("{name} を多項式に直せません")))?;
                    return super::matrix::polynomial(&c, &m).map(super::matrix::EMat::into_term);
                }
            }
        }
        // 行列・ベクトルを渡した関数は、本体に入れてから（特異値・上限の命令は、式の中の行列を読む。文書 33 の TS3）
        if self.frames.is_empty() && self.depth < 32 {
            let shown = |a: &Expr| matches!(crate::expand::isolated(|| crate::expand::matrix_value(a, self.params)), Ok(Some((_, c, _))) if c > 1);
            let form = if args.iter().any(shown) { crate::expand::inlined(&Expr::Apply { name: name.into(), primes: 0, args: args.to_vec() }) } else { None };
            if let Some(form) = form {
                self.depth += 1;
                let r = self.term(&form);
                self.depth -= 1;
                return r;
            }
        }
        // 点 1 つを渡した f(A)・f((1,2)+v) は、成分ごとの引数（今の道と同じ）
        let spread = if let ([a], true) = (args, formal.len() > 1) { super::matrix::EMat::of_term(&self.term(a)?).filter(|m| m.a.len() == formal.len() && (m.rows == 1 || m.cols == 1)) } else { None };
        if formal.len() != args.len() && spread.is_none() {
            return Err(Stop::NotFound(format!("{name} の引数の数が違います")));
        }
        if self.depth >= 32 {
            return Err(Stop::NotFound("定義の呼び出しが深すぎます".into()));
        }
        let values = match spread {
            Some(m) => m.a,
            None => args.iter().map(|a| self.term(a)).collect::<Result<Vec<_>, _>>()?,
        };
        let body = self.apart(&body, &values);
        self.frames.push(Frame { vars: formal.into_iter().zip(values).collect(), barrier: true });
        self.depth += 1;
        let r = self.term(&body);
        self.depth -= 1;
        self.frames.pop();
        r
    }

    /// 定義の本体の積分・和・極限の変数が、渡した値の中の文字と同じ名前なら、別の文字に替えた本体。
    /// $\hat f(\xi)=\int f(x)e^{-2\pi ix\xi}dx$ の $\hat f(x)$ で、外の $x$ が積分の変数と混ざらないように
    fn apart(&self, body: &Expr, values: &[Term]) -> Expr {
        let clash = |v: &str| values.iter().any(|t| super::circle::uses(t, v));
        body.rewrite(&|e| {
            let Expr::Binder { op, var, args, body } = e else { return None };
            if !crate::parser::binds(op) || !clash(var) {
                return None;
            }
            // 中で使っている文字（内側の積分・和の変数も）
            let mut used = Vec::new();
            e.collect_vars(&mut used);
            let inner = std::cell::RefCell::new(Vec::new());
            e.rewrite(&|e| {
                if let Expr::Binder { var, .. } = e {
                    inner.borrow_mut().push(var.clone());
                }
                None
            });
            used.extend(inner.into_inner());
            let whole = matches!(var.as_bytes(), [b'i'..=b'n']);
            let letters: &[&str] = if whole { &["k", "j", "m", "l", "n", "p", "q"] } else { &["t", "s", "r", "u", "v", "p", "q"] };
            let new = letters.iter().find(|l| !clash(l) && !used.iter().any(|u| u == *l) && self.defs.get(l).is_none() && !self.params.contains_key(**l) && self.lookup(l).is_none())?;
            let swap = |e: &Expr| e.substitute(&|v: &str| (v == var).then(|| Expr::Var((*new).into())));
            // 範囲の端は変数の外。集合の条件は、変数を使う
            let args = args.iter().map(|a| self.apart(&if matches!(a, Expr::Cond(_)) { swap(a) } else { a.clone() }, values)).collect();
            Some(Expr::Binder { op: op.clone(), var: (*new).into(), args, body: Box::new(self.apart(&swap(body), values)) })
        })
    }

    /// 点での値 `@at(式, x, a, y, b, …)`: 変数を文字のまま式を作ってから、値を入れる（`@at(@diff(x) …, x, π/3)` の微分係数）
    /// 方向微分の向きの成分・長さ・座標 x, y, z の式の中身
    fn directional_parts(&mut self, u: &Expr, body: &Expr) -> Result<(Vec<Term>, Term, Term), Stop> {
        let v = match self.term(u)? {
            Term::Tuple(v) => v,
            t => super::matrix::EMat::of_term(&t).filter(|m| m.rows == 1 || m.cols == 1).map(|m| m.a).ok_or_else(|| Stop::NotFound("向きがベクトルでない".into()))?,
        };
        if !(1..=3).contains(&v.len()) {
            return Err(Stop::NotFound("向きの成分は 3 つまで".into()));
        }
        let letters: Vec<(String, Term)> = ["x", "y", "z"][..v.len()].iter().map(|l| (l.to_string(), Term::Sym((*l).into()))).collect();
        let body = match body {
            Expr::Var(f) if self.defs.get(f).is_some() => Expr::Apply { name: f.clone(), primes: 0, args: letters.iter().map(|l| Expr::Var(l.0.clone())).collect() },
            e => e.clone(),
        };
        let f = self.term_with(letters, &body)?;
        self.analytic = true;
        let size = length(&v)?;
        Ok((v, size, f))
    }

    /// 向きの微分 `@ddir(u) f`（長さ 1 に直す）・`@dirv(v) f`（定義のとおり）: 勾配との内積
    fn directional(&mut self, u: &Expr, body: &Expr, unit: bool) -> Result<Term, Stop> {
        let (v, size, f) = self.directional_parts(u, body)?;
        let parts = v.iter().zip(["x", "y", "z"]).map(|(c, x)| Ok(mul(vec![c.clone(), super::diff::diff(&f, x)?]))).collect::<Result<Vec<_>, Stop>>()?;
        Ok(if unit { div(add(parts), size) } else { add(parts) })
    }

    /// 点での向きの微分: $\lim_{h\to0}\frac{f(a+hv)-f(a)}h$
    fn directional_at(&mut self, u: &Expr, body: &Expr, point: &[(String, Term)], unit: bool) -> Result<Term, Stop> {
        use super::limit::{limit, Lim, Point};
        let (v, size, f) = self.directional_parts(u, body)?;
        let h = Term::Sym("#h".into());
        let (mut along, mut here) = (f.clone(), f);
        for (x, c) in ["x", "y", "z"].iter().zip(&v) {
            let Some((_, a)) = point.iter().find(|p| p.0 == *x) else { return Err(Stop::NotFound(format!("点の {x} の値が無い"))) };
            let zero = |()| Stop::NotFound("0 で割っています".into());
            along = super::diff::subst_checked(&along, x, &add(vec![a.clone(), mul(vec![h.clone(), c.clone()])])).map_err(zero)?;
            here = super::diff::subst_checked(&here, x, a).map_err(zero)?;
        }
        let quotient = div(sub(along, here), h);
        match limit(&quotient, "#h", &Point::Finite(Term::zero()), 0)? {
            Lim::Value(t) => Ok(if unit { div(t, size) } else { t }),
            Lim::PlusInf => Err(Stop::NotExist("+∞ に発散します".into())),
            Lim::MinusInf => Err(Stop::NotExist("−∞ に発散します".into())),
        }
    }

    fn at(&mut self, args: &[Expr]) -> Result<Term, Stop> {
        if args.len() < 3 || args.len() % 2 == 0 {
            return Err(Stop::NotFound("点での値の書き方が違います".into()));
        }
        let mut pairs = Vec::new();
        for k in (1..args.len()).step_by(2) {
            let Expr::Var(name) = &args[k] else { return Err(Stop::NotFound("点での値の変数が名前ではありません".into())) };
            pairs.push((name.clone(), self.term(&args[k + 1])?));
        }
        // 点での方向微分は、定義の極限で（文書 41 の CG2）
        if let Expr::Op { op, args: d } = &args[0] {
            if matches!(op.as_str(), "ddir" | "dirv") && d.len() == 2 {
                return self.directional_at(&d[0], &d[1], &pairs, op == "ddir");
            }
        }

        // 折れ目のある関数の分数階の微積分は、点を入れてから場合を選ぶ（文書 41 の CG9）
        if let [Expr::Binder { op, var, args: d, body }, Expr::Var(name), at] = args {
            if crate::discrete::keeps_variable(op) {
                let d: Vec<Expr> = std::iter::once(Expr::Var(var.clone())).chain(d.iter().cloned()).chain([(**body).clone()]).collect();
                if let Some(Ok(form)) = crate::discrete::exact_form(self.defs, self.params, op, &d) {
                    if has_cases(&form) {
                        return self.term(&crate::discrete::put(&form, name, at));
                    }
                }
            }
        }
        // 入れる値は複素数のこともあるので、文字には性質を付けない（EX8）
        let saved: Vec<(String, Option<Props>)> = pairs.iter().map(|(n, _)| (n.clone(), self.assume.set(n, Props::NONE))).collect();
        self.frames.push(Frame { vars: pairs.iter().map(|(n, _)| (n.clone(), Term::Sym(n.clone()))).collect(), barrier: false });
        // 中の積分の答えは、入れる値のそばの数で確かめる（文書 41 の CG3）
        let around: Vec<_> = pairs.iter().filter(|(_, v)| super::term::is_real_number(v)).flat_map(|(n, v)| super::multiple::near(n, &super::limit::Point::Finite(v.clone()), 0)).collect();
        let body = super::multiple::with_outer(&around, || self.term(&args[0]));
        self.frames.pop();
        for (n, old) in saved.into_iter().rev() {
            self.assume.restore(&n, old);
        }
        let body = body?;
        // 導関数を、|u| の中身 u が実数でない点に入れない（#344。[`super::diff::complex_abs_at`]）
        if uses_derivative(&args[0]) && pairs.iter().any(|(n, v)| super::diff::complex_abs_at(&body, n, v)) {
            return Err(Stop::NotFound(COMPLEX_ABS.into()));
        }
        let mut t = body.clone();
        let mut divides_by_zero = false;
        for (n, v) in &pairs {
            match super::diff::subst_checked(&t, n, v) {
                Ok(u) => t = u,
                Err(()) => {
                    divides_by_zero = true;
                    break;
                }
            }
        }
        if divides_by_zero && pairs.len() != 1 {
            return Err(Stop::NotFound("0 で割っています".into()));
        }
        // 1 変数で、入れると 0 で割る（|x| の 0 の導関数）なら、左右の極限で決める（文書 8 の DF0）
        if (divides_by_zero || t.has_division_by_zero()) && pairs.len() == 1 {
            use super::limit::{limit, Lim, Point};
            let (n, v) = &pairs[0];
            let right = limit(&body, n, &Point::Finite(v.clone()), 1);
            let left = limit(&body, n, &Point::Finite(v.clone()), -1);
            self.analytic = true;
            return match (left, right) {
                (Ok(Lim::Value(l)), Ok(Lim::Value(r))) if l == r => Ok(l),
                // 左右とも同じ無限大（1/x の導関数 −1/x² の 0）: 違うのではなく、どちらも発散する（#264）
                (Ok(l @ (Lim::PlusInf | Lim::MinusInf)), Ok(r)) if l == r => {
                    let s = if l == Lim::PlusInf { "+∞" } else { "−∞" };
                    Err(Stop::NotExist(format!(
                        "${n} = {}$ で、左からも右からも {s} に発散します",
                        super::latex::to_latex(v, &super::latex::Style::default())
                    )))
                }
                (Ok(l), Ok(r)) => {
                    let show = |x: &Lim| match x {
                        Lim::Value(t) => format!("${}$", super::latex::to_latex(t, &super::latex::Style::default())),
                        Lim::PlusInf => "+∞".into(),
                        Lim::MinusInf => "−∞".into(),
                    };
                    Err(Stop::NotExist(format!("${n} = {}$ で、左からの極限 {} と右からの極限 {} が違います", super::latex::to_latex(v, &super::latex::Style::default()), show(&l), show(&r))))
                }
                _ => Err(Stop::NotFound("0 で割っています".into())),
            };
        }
        Ok(t)
    }

    /// 図形の命令: 点の成分を文字に置いて今の道と同じ式（[`crate::expand::geometry::call`]）を作り、成分の厳密な値を入れる
    fn geometry(&mut self, op: &str, args: &[Expr]) -> Result<Term, Stop> {
        let mut vars = Vec::new();
        let mut put = |t: Term| {
            let name = format!("#g{}", vars.len());
            vars.push((name.clone(), t));
            Expr::Var(name)
        };
        let mut shaped = Vec::with_capacity(args.len());
        for a in args {
            shaped.push(match self.term(a)? {
                Term::Tuple(v) => Expr::Tuple(v.into_iter().map(&mut put).collect()),
                // 点の並び（円との交点 2 つなど）は、点ごとに
                Term::List(v) if v.iter().all(|p| matches!(p, Term::Tuple(_))) => {
                    let one = |p: Term| if let Term::Tuple(v) = p { Expr::Tuple(v.into_iter().map(&mut put).collect()) } else { put(p) };
                    Expr::list(v.into_iter().map(one).collect())
                }
                Term::List(_) | Term::Matrix(..) => return Err(Stop::NotFound("図形の命令には、点か点の並びを書いてください".into())),
                t => put(t),
            });
        }
        let e = crate::expand::geometry::call(op, &shaped).map_err(Stop::NotFound)?;
        self.term_with(vars, &e)
    }

    /// 行列の演算（文書 8 の LA0）
    fn matrix_op(&mut self, op: &str, args: &[Expr]) -> Result<Term, Stop> {
        use super::matrix::{self as m, EMat};
        if op == "norm" {
            // 行列の ‖A‖（文書 33 の TS3）
            if let Some(form) = self.plain_matrix(args).and_then(|a| crate::views::subspaces::values::exact_form(op, &a, self.params)) {
                return self.term(&form.map_err(Stop::NotFound)?);
            }
        }
        // 積の積分の行列式は、値を式で書けなくても e^{∫tr A}（文書 41 の CG6）
        if let ("det", Some(Expr::Binder { op: of, var, args: ends, body })) = (op, args.first()) {
            if crate::views::product_integral::is_name(of) {
                return crate::views::product_integral::closed::det(self, of, var, ends, body);
            }
        }
        let vals = match args.iter().map(|a| self.term(a)).collect::<Result<Vec<_>, _>>() {
            // 固有値 0 があって log M が無い tr(M log M)（0 log 0 = 0 と約束した値）
            Err(e) if op == "tr" => return crate::views::tensor_uses::entropy::exact_trace_log(&args[0], &mut |e| self.term(e)).unwrap_or(Err(e)),
            v => v?,
        };
        let mat = |t: &Term| EMat::of_term(t).ok_or_else(|| Stop::NotFound(format!("@{op} は行列かベクトルに使ってください")));
        Ok(match (op, vals.as_slice()) {
            // 1 × 1（数）の行列式は、その数（今の道と同じ）
            ("det", [a]) => match EMat::of_term(a) {
                Some(x) => m::det(&x)?,
                None if matches!(a, Term::List(_)) => return Err(Stop::NotFound("@det は行列かベクトルに使ってください".into())),
                None => a.clone(),
            },
            ("tr", [a]) if EMat::of_term(a).is_none() && !matches!(a, Term::List(_)) => a.clone(),
            ("tr", [a]) => {
                let x = mat(a)?;
                if x.rows != x.cols {
                    return Err(Stop::NotFound("トレースは正方行列に使ってください".into()));
                }
                add((0..x.rows).map(|i| x.at(i, i).clone()).collect())
            }
            ("inv", [a]) => m::inverse(&mat(a)?)?.into_term(),
            ("pinv", [a]) => m::pseudo_inverse(&EMat::of_term(a).unwrap_or(EMat { rows: 1, cols: 1, a: vec![a.clone()] }))?.into_term(),
            ("adj", [a]) => m::adjugate(&EMat::of_term(a).unwrap_or(EMat { rows: 1, cols: 1, a: vec![a.clone()] }))?.into_term(),
            ("diag", [Term::Tuple(v)]) => m::diagonal(v)?.into_term(),
            ("diag", v) => m::diagonal(v)?.into_term(),
            ("transpose", [a]) => mat(a)?.transpose().into_term(),
            ("rank", [a]) => Term::int(m::rank(&mat(a)?) as i64),
            ("norm", [a]) => {
                let Ok(x) = mat(a) else {
                    // 数の ‖x‖ は |x|（今の道と同じ）
                    return self.term(&Expr::Call(crate::functions::Func::Abs, vec![args[0].clone()]));
                };
                // 行列の ‖A‖ は作用素ノルム（最大の特異値）
                if x.rows > 1 && x.cols > 1 {
                    return self.view_form(op, args);
                }
                length(&x.a)?
            }
            ("dot", [a, b]) => {
                let (x, y) = (mat(a)?, mat(b)?);
                if x.a.len() != y.a.len() {
                    return Err(Stop::NotFound("内積の成分の数が違います".into()));
                }
                // 複素数の成分は、後ろを共役に（描く道と同じ）
                let turned = |t: &Term| t.is_number() && !super::ball::value(t, 64).is_ok_and(|b| b.is_real());
                let y = if x.a.iter().chain(&y.a).any(turned) { conjugated(&y) } else { y };
                add(x.a.iter().zip(&y.a).map(|(p, q)| mul(vec![p.clone(), q.clone()])).collect())
            }
            _ => return Err(Stop::NotFound(format!("@{op} の書き方はまだ厳密に計算できません"))),
        })
    }

    /// ヤコビ行列 J_F(u, v)・∂(X, Y)/∂(u, v)（文書 30 の DF14。今の道の [`crate::views::jacobian`] と同じ意味）
    fn jacobian(&mut self, op: &str, args: &[Expr]) -> Result<Term, Stop> {
        let table = |v: &Term, vars: &[String]| -> Result<Term, Stop> {
            let parts = if let Term::Tuple(items) = v { items.clone() } else { vec![v.clone()] };
            let mut a = Vec::new();
            for p in &parts {
                for x in vars {
                    a.push(super::diff::diff(p, x)?);
                }
            }
            Ok(super::matrix::EMat { rows: parts.len(), cols: vars.len(), a }.into_term())
        };
        let defs = self.defs;
        let known = |n: &str| match defs.get(n) {
            Some(Def::Function { args, .. }) => Some(args.len()),
            _ => None,
        };
        self.analytic = true;
        if op == "jacobianof" {
            let [top, vars @ ..] = args else { return Err(Stop::NotFound("ヤコビ行列の書き方が違います".into())) };
            let names: Vec<String> = vars.iter().filter_map(|v| if let Expr::Var(n) = v { Some(n.clone()) } else { None }).collect();
            let top = crate::views::jacobian::numerator(top, vars, &known).map_err(Stop::NotFound)?;
            // 定義 g(u, v) = ∂(…)/∂(u, v) の中では、u・v にもう渡した値がある。文字のまま微分してから、その値を入れる
            let at = vars.iter().map(|v| self.term(v)).collect::<Result<Vec<_>, _>>();
            let v = self.symbols(&names, |c| c.term(&top))?;
            let hold: Vec<String> = (0..names.len()).map(|k| format!("#j{k}")).collect();
            let mut t = table(&v, &names)?;
            let Ok(at) = at else { return Ok(t) };
            for (n, h) in names.iter().zip(&hold) {
                t = super::diff::subst(&t, n, &Term::Sym(h.clone()));
            }
            for (h, v) in hold.iter().zip(&at) {
                t = super::diff::subst_checked(&t, h, v).map_err(|()| Stop::NotFound("0 で割っています".into()))?;
            }
            return Ok(t);
        }
        let Some(Expr::Var(f)) = args.first() else { return Err(Stop::NotFound("ヤコビ行列の書き方が違います".into())) };
        let Some(n) = known(f) else { return Err(Stop::NotFound(format!("{f} のヤコビ行列はまだ厳密に計算できません"))) };
        let given = if args.len() == 1 {
            let Some(Def::Function { args, .. }) = defs.get(f) else { unreachable!() };
            args.iter().map(|a| self.term(&Expr::Var(a.clone()))).collect::<Result<Vec<_>, _>>()?
        } else {
            args[1..].iter().map(|a| self.term(a)).collect::<Result<Vec<_>, _>>()?
        };
        let at = match given.as_slice() {
            [Term::Tuple(items)] => items.clone(),
            _ => given,
        };
        if at.len() != n {
            return Err(Stop::NotFound(format!("{f} の引数の数が違います")));
        }
        let names: Vec<String> = (0..n).map(|k| format!("#j{k}")).collect();
        let call = Expr::Apply { name: f.clone(), primes: 0, args: names.iter().map(|n| Expr::Var(n.clone())).collect() };
        let mut v = self.symbols(&names, |c| c.term(&call))?;
        if op == "hessian" {
            if matches!(v, Term::Tuple(_)) {
                return Err(Stop::NotFound(format!("{f} の値がベクトルなので、ヘッセ行列はありません")));
            }
            v = Term::Tuple(names.iter().map(|x| super::diff::diff(&v, x)).collect::<Result<Vec<_>, _>>()?);
        }
        let mut t = table(&v, &names)?;
        for (x, v) in names.iter().zip(&at) {
            t = super::diff::subst_checked(&t, x, v).map_err(|()| Stop::NotFound("0 で割っています".into()))?;
        }
        Ok(t)
    }

    /// 名前を、性質の無い文字のまま使って変換する
    pub(super) fn symbols<T>(&mut self, names: &[String], f: impl FnOnce(&mut Self) -> Result<T, Stop>) -> Result<T, Stop> {
        let saved: Vec<Option<Props>> = names.iter().map(|n| self.assume.set(n, Props::NONE)).collect();
        self.frames.push(Frame { vars: names.iter().map(|n| (n.clone(), Term::Sym(n.clone()))).collect(), barrier: false });
        let r = f(self);
        self.frames.pop();
        for (n, old) in names.iter().zip(saved).rev() {
            self.assume.restore(n, old);
        }
        r
    }

    /// ∇・∇·・∇×・∇²（座標 x, y, z について。今の道の `vector_operator` と同じ意味。文書 8 の DF0）
    fn vector_operator(&mut self, op: &str, arg: &Expr) -> Result<Term, Stop> {
        use super::diff::diff;
        const XYZ: [&str; 3] = ["x", "y", "z"];
        // ∇f · ∇g は (∇f) · (∇g)
        if op == "grad" {
            if let Some((f, field, whole)) = crate::expand::gradient_factor(arg) {
                if matches!(self.term(field)?, Term::Tuple(_)) && !matches!(self.term(f)?, Term::Tuple(_)) {
                    return self.term(&whole);
                }
            }
        }
        let v = self.term(arg)?;
        self.analytic = true;
        let sub = |a: Term, b: Term| add(vec![a, neg(b)]);
        Ok(match (op, &v) {
            ("grad", Term::Tuple(_)) | ("lap", Term::Tuple(_)) => return Err(Stop::NotFound("∇・∇² はスカラーの式に使ってください".into())),
            ("grad", _) => Term::Tuple(XYZ.iter().map(|c| diff(&v, c)).collect::<Result<_, _>>()?),
            ("lap", _) => add(XYZ.iter().map(|c| diff(&diff(&v, c)?, c)).collect::<Result<_, _>>()?),
            ("div", Term::Tuple(items)) if items.len() <= 3 => add(items.iter().zip(XYZ).map(|(f, c)| diff(f, c)).collect::<Result<_, _>>()?),
            ("rot" | "curl", Term::Tuple(items)) if items.len() == 2 => sub(diff(&items[1], "x")?, diff(&items[0], "y")?),
            ("rot" | "curl", Term::Tuple(items)) if items.len() == 3 => {
                let (p, q, r) = (&items[0], &items[1], &items[2]);
                Term::Tuple(vec![sub(diff(r, "y")?, diff(q, "z")?), sub(diff(p, "z")?, diff(r, "x")?), sub(diff(q, "x")?, diff(p, "y")?)])
            }
            _ => return Err(Stop::NotFound("∇·・∇× は 2 成分か 3 成分のベクトル場に使ってください".into())),
        })
    }

    /// 束縛した変数に値を入れて中身を変換する
    fn with_bound<T>(&mut self, var: &str, value: Term, f: impl FnOnce(&mut Self) -> Result<T, Stop>) -> Result<T, Stop> {
        self.frames.push(Frame { vars: vec![(var.to_string(), value)], barrier: false });
        let r = f(self);
        self.frames.pop();
        r
    }

    /// 文字 `var` に性質 `props` を付けて `f` を動かし、終わったら前の性質に戻す（EX8）
    pub(crate) fn under<T>(&mut self, var: &str, props: Props, f: impl FnOnce(&mut Self) -> Result<T, Stop>) -> Result<T, Stop> {
        let old = self.assume.set(var, props);
        let r = f(self);
        self.assume.restore(var, old);
        r
    }

    /// 名前 `name` に値と性質を結び付ける（[`Self::release`] で戻す。文字の条件つきの答え。文書 41 の CG3）
    pub(crate) fn hold(&mut self, name: &str, value: Term, props: Props) -> Option<Props> {
        self.frames.push(Frame { vars: vec![(name.to_string(), value)], barrier: false });
        self.assume.set(name, props)
    }

    /// [`Self::hold`] の前に戻す
    pub(crate) fn release(&mut self, name: &str, old: Option<Props>) {
        self.frames.pop();
        self.assume.restore(name, old);
    }

    /// 不定積分の中身（`var` は性質なしの文字のまま）。有理関数の積分の根の和の答え（`rational_int::report`）が使う
    pub fn integrand(&mut self, var: &str, body: &Expr) -> Result<Term, Stop> {
        self.under(var, Props::NONE, |c| c.symbol_body(var, body))
    }

    /// 等式で書いた複素平面の経路（円でないもの。数でたどった片の列）
    pub(crate) fn traced_path(&self, conds: &[Expr]) -> Option<crate::contour::Contour> {
        self.numeric_path(&Expr::Var(crate::contour::COMPLEX_VAR.into()), conds)
    }

    /// 複素平面の経路 `@intset(over, conds…)` を、数の片の列に
    pub(crate) fn numeric_path(&self, over: &Expr, conds: &[Expr]) -> Option<crate::contour::Contour> {
        crate::expand::isolated(|| crate::expand::Expander::new(self.defs, self.params).complex_path(over, conds)).ok().flatten()
    }

    /// 複素平面の経路の上の積分（$dz$・$\lvert dz\rvert$）。留数で決まる閉じた曲線は留数で、ほかは経路の式を入れて（[`super::path_integral`]）
    fn path_integral(&mut self, args: &[Expr]) -> Result<Option<Term>, Stop> {
        // 向きを逆にした経路 −C: dz の積分は符号が変わり、|dz| の積分は同じ
        let back = |a: &Expr| matches!(a, Expr::Op { op, .. } if op == "mode:rev");
        let turns = args.iter().filter(|a| back(a)).count();
        if turns > 0 {
            let ahead: Vec<Expr> = args.iter().filter(|a| !back(a)).cloned().collect();
            let same = turns % 2 == 0 || super::path_integral::mark(&ahead) == Some(true);
            return Ok(self.path_integral(&ahead)?.map(|v| if same { v } else { super::term::neg(v) }));
        }
        // 中身に別の z がある経路（$\oint_{\lvert w\rvert=1}\oint_{\lvert z\rvert=1}\cdots dz\,dw$ の外側。[`crate::contour::lettered`]）は、円の留数だけ
        if args.iter().any(|a| matches!(a, Expr::Op { op, .. } if op.starts_with(crate::contour::INNER))) {
            // 名前の曲線 C は、決めた等式に開く（条件の文字は、この積分の文字に）
            if let [Expr::Var(name), Expr::Op { op, .. }, body] = args {
                let own = op.strip_prefix(crate::contour::INNER).map(|v| Expr::Var(format!("#{v}")));
                if let (Some(own), Some(conds)) = (own, crate::expand::level_conditions(name)) {
                    let conds = conds.iter().map(|c| c.substitute(&|v: &str| (v == crate::contour::COMPLEX_VAR).then(|| own.clone())));
                    let opened: Vec<Expr> = std::iter::once(own.clone()).chain(conds).chain([args[1].clone(), body.clone()]).collect();
                    return super::residue::circle_contour(self, &opened).map(Some);
                }
            }
            return super::residue::circle_contour(self, args).map(Some);
        }
        let Some(length) = super::path_integral::mark(args) else { return Ok(None) };
        let curve = !length && matches!(args.first(), Some(Expr::Var(v)) if v == crate::contour::COMPLEX_VAR);
        let beside = args.last().is_some_and(|f| crate::contour::principal::beside_continued(f, crate::contour::COMPLEX_VAR, self.defs, self.params));
        let first = if curve && !beside { super::residue::contour_handler(self, args).map(Some) } else { Ok(None) };
        match first {
            Ok(None) => super::path_integral::value(self, args),
            Err(Stop::NotFound(why)) => super::path_integral::value(self, args)?.ok_or(Stop::NotFound(why)).map(Some),
            r => r,
        }
    }

    /// 束縛した文字 `var` を文字 `Sym` のまま中身を変換し、今の性質で書き換える
    pub(crate) fn symbol_body(&mut self, var: &str, body: &Expr) -> Result<Term, Stop> {
        let t = self.with_bound(var, Term::Sym(var.to_string()), |c| c.term(body))?;
        // 名前で呼んだ関数の中の、場合の決まらない場合分け
        if undecided(&t) {
            return Err(Stop::NotFound(NO_CASE.into()));
        }
        Ok(assume::refine(&t, &self.assume))
    }

    /// 端（数か ±∞）の符号。実数と分からなければ None
    pub(crate) fn end_sign(&self, p: &super::limit::Point) -> Option<Sign> {
        use super::limit::Point;
        match p {
            Point::PlusInf => Some(Sign::Pos),
            Point::MinusInf => Some(Sign::Neg),
            Point::Finite(t) => assume::is_real(t, &self.assume).then(|| assume::sign(t, &self.assume)),
        }
    }

    /// スライダーの名前か（範囲の積分の媒介変数の見分け。文書 8 の IG3）
    pub(crate) fn is_slider(&self, name: &str) -> bool {
        self.params.contains_key(name)
    }

    /// 集合の上の Σ・Π `@sumset(n; 条件) 項`（文書 19 の EL14）。添字の集合は今の道と同じに読む（[`crate::expand::index_set`]。p の慣習も）:
    /// 並べた値は項を足す（掛ける）、k ≥ a の集合は Σ・Π の ∞、素数全体はオイラー積（[`super::infinite_prod::euler_product`]）
    fn set_sum_or_prod(&mut self, sum: bool, args: &[Expr]) -> Result<Term, Stop> {
        use crate::expand::IndexSet;
        // 実数の番号の等式には、外の文字に入れた分数も先に入れる（$w(u,v)=\sum_{F(x,y)=(u,v)}\cdots$ の w(3, 1/4)）
        let placed = if let [vars, Expr::Cond(cond), body] = args {
            let mut own = Vec::new();
            vars.collect_vars(&mut own);
            let given = |n: &str| {
                let Some(Term::Num(q)) = (!own.iter().any(|v| v == n)).then(|| self.lookup(n)).flatten() else { return None };
                let whole = |v: &dashu::integer::IBig| i64::try_from(v).ok().filter(|v| v.abs() < 1 << 53).map(|v| Expr::Num(v as f64));
                let (top, low) = (whole(q.numerator())?, whole(&dashu::integer::IBig::from(q.denominator().clone()))?);
                Some(if matches!(low, Expr::Num(1.0)) { top } else { Expr::Bin(BinOp::Div, Box::new(top), Box::new(low)) })
            };
            Some([vars.clone(), Expr::Cond(Box::new(crate::logic::substitute(cond, &given))), body.clone()])
        } else {
            None
        };
        if let Some(e) = crate::discrete::real_index::rewritten(sum, placed.as_ref().map_or(args, |a| a.as_slice()), self.params) {
            return self.term(&e.map_err(Stop::NotFound)?);
        }
        if let Some(e) = crate::discrete::complex_index::rewritten(sum, args, self.params) {
            return self.term(&e.map_err(Stop::NotFound)?);
        }
        // 番号が点 p ∈ A なら、成分の組に開く（文書 30 の NX2）
        let points = crate::views::point_letters::sum_arguments(args);
        let args = points.as_deref().unwrap_or(args);
        let [vars, Expr::Cond(cond), body] = args else { return Err(Stop::NotFound("集合の上の Σ・Π の書き方はまだ厳密に計算できません".into())) };
        // 定義の引数・外の番号に入れた数を、範囲の条件にも入れる（$f(n)=\sum_{d\mid n}d$ の f(12)。文書 36 の RG3）
        let mut own = Vec::new();
        vars.collect_vars(&mut own);
        let given = |n: &str| {
            let Some(Term::Num(q)) = (!own.iter().any(|v| v == n)).then(|| self.lookup(n)).flatten() else { return None };
            num::as_int(&q).and_then(|v| i64::try_from(&v).ok()).filter(|v| v.abs() < 1 << 53).map(|v| Expr::Num(v as f64))
        };
        let cond = &crate::logic::substitute(cond, &given);
        let (names, set) = match crate::expand::index_set_for(sum, vars, cond, Some(body), self.params) {
            Ok(found) => found,
            // 端が文字の $\sum_{1\le k<n}$・$\sum_{k\le n}$ は、端を書いた形で（端の文字が整数と分からなければ、その道が断る。bg1）
            Err(why) => {
                if let Some(v) = super::cube::total(self, sum, vars, cond, body) {
                    return v;
                }
                let Expr::Var(v) = vars else { return Err(Stop::NotFound(why)) };
                let ends = crate::expand::ends::letter_ends(cond, v).filter(|_| v != "p").ok_or(Stop::NotFound(why))?;
                return finite_sum_or_prod(self, v, &ends, body, sum);
            }
        };
        match set {
            IndexSet::Values(values) => {
                if values.len() > MAX_FINITE_TERMS as usize {
                    return Err(Stop::NotFound("項が多すぎます（閉じた形はまだ計算できません）".into()));
                }
                let mut parts = Vec::with_capacity(values.len());
                for vals in values {
                    let mut bound = Vec::with_capacity(names.len());
                    for (n, v) in names.iter().zip(vals) {
                        let q = num::rat_of_literal(v).ok_or_else(|| Stop::NotFound("添字の値が有限ではありません".into()))?;
                        bound.push((n.clone(), Term::Num(q)));
                    }
                    parts.push(self.term_with(bound, body)?);
                }
                if sum && parts.iter().any(|t| matches!(t, Term::Tuple(_))) {
                    let mut all = parts.into_iter();
                    let first = all.next().unwrap_or(Term::int(0));
                    return all.try_fold(first, |s, t| linear_bin(BinOp::Add, &s, &t)?.ok_or_else(|| Stop::NotFound("点と数は足せません".into())));
                }
                Ok(if sum { add(parts) } else { mul(parts) })
            }
            IndexSet::Arithmetic { from, step } => self.term(&crate::expand::arithmetic_binder(sum, &names[0], from, step, body)),
            IndexSet::Below { to } => self.term(&crate::expand::below_binder(sum, &names[0], to, body)),
            IndexSet::Primes { from } => {
                let var = names[0].as_str();
                let t = self.under(var, assume::index_props(&Int::from(2)), |c| c.symbol_body(var, body))?;
                self.analytic = true;
                super::infinite_prod::euler_product(&t, var, from, sum)
            }
        }
    }

    /// 端の式 `t` の文字に整数を入れれば、いつも整数になるか。整数と分からない文字は、番号らしい名前（座標でない）で、
    /// スライダーなら今の値が整数のときだけ、番号とみなす
    pub(crate) fn whole_letters(&self, t: &Term) -> bool {
        if t.is_number() || assume::is_integer(t, &self.assume) {
            return true;
        }
        let mut names = Vec::new();
        super::solve::collect_syms(t, &mut names);
        let index = |n: &String| {
            self.assume.get(n).has(Props::INTEGER)
                || !n.starts_with('#') && !matches!(n.as_str(), "x" | "y" | "z" | "t" | "u" | "v") && crate::equation::coord_index(n).is_none() && self.params.get(n).is_none_or(|v| v.im == 0.0 && v.re.fract() == 0.0)
        };
        if !names.iter().all(index) {
            return false;
        }
        // 整数でない値になる所が見つかれば（$\sum_{k=1}^{n/2}$）、閉じた形は使えない
        (1..=12).all(|k| {
            let v = names.iter().enumerate().fold(t.clone(), |t, (i, n)| super::diff::subst(&t, n, &Term::int(k + i as i64)));
            v.as_rat().is_none_or(|q| num::as_int(q).is_some())
        })
    }

    /// Σ・Π の数の端: 下の端（`up`）以上の最初の整数・上の端以下の最後の整数。整数に近すぎて決まらない値は、値にしない
    fn whole_end(&mut self, e: &Expr, up: bool) -> Result<Int, Stop> {
        let t = self.term(e)?;
        if let Some(q) = t.as_rat() {
            return Ok(if up { q.ceil() } else { q.floor() });
        }
        let end = if up { "Σ・Π の下端" } else { "Σ・Π の上端" };
        let v = super::circle::real(&t).filter(|v| v.abs() < 1e12 && (v - v.round()).abs() > 1e-6);
        v.map(|v| Int::from(if up { v.ceil() } else { v.floor() } as i64)).ok_or_else(|| Stop::NotFound(format!("{end}が整数の数になりません")))
    }

    /// 2 重の級数 $\sum_{m\ge a}\sum_{n\ge b}t$ の節の値（[`super::double_sum`] で決まるときだけ）
    pub(crate) fn double_series(&mut self, e: &Expr) -> Option<Result<Term, Stop>> {
        let Expr::Binder { var, args, body, .. } = e else { return None };
        let a = self.whole_end(args.first()?, true).ok()?;
        nested_sum(self, var, &a, body)
    }

    /// 整数になる式（Σ の範囲など）
    pub(crate) fn integer(&mut self, e: &Expr, what: &str) -> Result<Int, Stop> {
        let t = self.term(e)?;
        t.as_rat().and_then(num::as_int).ok_or_else(|| Stop::NotFound(format!("{what}が整数の数になりません")))
    }
}

/// 項の数が上限以下の、範囲が整数の数の Σ（無限の和・文字の範囲は文書 8 の DM1・SR1）
fn finite_sum(c: &mut Converter, var: &str, args: &[Expr], body: &Expr) -> Result<Term, Stop> {
    finite_sum_or_prod(c, var, args, body, true)
}

fn finite_prod(c: &mut Converter, var: &str, args: &[Expr], body: &Expr) -> Result<Term, Stop> {
    finite_sum_or_prod(c, var, args, body, false)
}

const MAX_FINITE_TERMS: i64 = 10_000;
/// これより短い和は、多項式でも 1 項ずつ足す
const SHORT_SUM: i64 = 64;

/// 番号 `own` によらない、0 でない数か（数と値の決まった文字の、積・商・べき）
fn nonzero_number(c: &Converter, e: &Expr, own: &[String]) -> bool {
    match e {
        Expr::Num(v) => v.is_finite() && *v != 0.0,
        Expr::Var(v) => !own.contains(v) && matches!(c.lookup(v), Some(Term::Num(q)) if !q.is_zero()),
        Expr::Neg(a) => nonzero_number(c, a, own),
        Expr::Bin(BinOp::Mul | BinOp::Div, a, b) => nonzero_number(c, a, own) && nonzero_number(c, b, own),
        Expr::Bin(BinOp::Pow, a, k) => matches!(**k, Expr::Num(k) if k.fract() == 0.0 && k.abs() <= 64.0) && nonzero_number(c, a, own),
        _ => false,
    }
}

/// 番号 `own` の多項式か: 数・番号・値の決まった外の番号の、和・差・積・正の整数の冪と、端が数の Σ だけでできた式（割り算は 0 でない数でだけなので、どの番号でも値がある）
fn polynomial_body(c: &Converter, e: &Expr, own: &mut Vec<String>) -> bool {
    match e {
        Expr::Num(v) => v.is_finite(),
        Expr::Var(v) => own.contains(v) || matches!(c.lookup(v), Some(Term::Num(_) | Term::Sym(_))),
        Expr::Neg(a) => polynomial_body(c, a, own),
        Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul, a, b) => polynomial_body(c, a, own) && polynomial_body(c, b, own),
        // 0 でないと分かる数で割る $\frac{k^2}{n^3}$
        Expr::Bin(BinOp::Div, a, b) => polynomial_body(c, a, own) && nonzero_number(c, b, own),
        Expr::Bin(BinOp::Pow, a, k) => matches!(**k, Expr::Num(k) if k.fract() == 0.0 && (1.0..=16.0).contains(&k)) && polynomial_body(c, a, own),
        Expr::Binder { op, var, args, body } if op == "sum" => {
            let whole = |e: &Expr| matches!(e, Expr::Num(v) if v.fract() == 0.0 && v.abs() < 1e15);
            if args.len() != 2 || !args.iter().all(whole) || own.contains(var) {
                return false;
            }
            own.push(var.clone());
            let ok = polynomial_body(c, body, own);
            own.pop();
            ok
        }
        _ => false,
    }
}

/// 中身が（外の添字だけの式）× 無限の和の $\sum_{m\ge a}\sum_{n\ge b}t$（[`super::double_sum`]）。
/// この道で決まらなければ None（中の和を先に閉じた形にする、今までの道へ）
fn nested_sum(c: &mut Converter, m: &str, a: &Int, body: &Expr) -> Option<Result<Term, Stop>> {
    let (front, inner) = match body {
        Expr::Bin(BinOp::Mul, f, s) => (Some(&**f), &**s),
        _ => (None, body),
    };
    let Expr::Binder { op, var: n, args, body: h } = inner else { return None };
    let [lo, hi] = args.as_slice() else { return None };
    if op != "sum" || n == m || hi.infinity_sign() != Some(1) || lo.infinity_sign().is_some() || lo.uses_var(m) || front.is_some_and(|f| f.uses_var(n)) {
        return None;
    }
    let b = c.whole_end(lo, true).ok()?;
    let (outer, own) = (assume::index_props(a), assume::index_props(&b));
    let whole = front.map_or((**h).clone(), |f| Expr::Bin(BinOp::Mul, Box::new(f.clone()), h.clone()));
    let found = c.under(m, outer, |c| {
        c.under(n, own, |c| {
            let t = c.with_bound(m, Term::Sym(m.to_string()), |c| c.symbol_body(n, &whole))?;
            let index = |name, from| super::double_sum::Index { name, from };
            super::double_sum::nested(&t, index(m, a), index(n, &b), &c.assume)
        })
    });
    match found {
        Err(Stop::NotFound(_)) => None,
        r => Some(r),
    }
}

fn finite_sum_or_prod(c: &mut Converter, var: &str, args: &[Expr], body: &Expr, sum: bool) -> Result<Term, Stop> {
    let [lo, hi] = args else { return Err(Stop::NotFound("Σ・Π の範囲の書き方はまだ厳密に計算できません".into())) };
    // 下の端が −∞ なら、上の端が ∞ の和・積に（両側なら、両方が値を持つときだけ。bg1）
    if let Some(e) = crate::expand::ends::from_minus_infinity(if sum { "sum" } else { "prod" }, var, args, body) {
        let halves = c.term(&e);
        if !sum || hi.infinity_sign() != Some(1) || !matches!(halves, Err(Stop::NotFound(_))) {
            return halves;
        }
        // 片側ずつでは閉じない全部の整数の上の和 $\sum\frac1{k^2+1}$・$\sum\frac1{(z-k)^2}$ は、留数で
        let t = c.under(var, Props::INTEGER, |c| c.symbol_body(var, body))?;
        let Some(whole) = super::two_sided::closed(&t, var).filter(|w| !w.symmetric) else { return halves };
        c.analytic = true;
        return Ok(whole.value);
    }
    if matches!(hi, Expr::Num(v) if v.is_infinite() && *v > 0.0) {
        // ∞ までの和（文書 8 の SR1）・積（LM5）。添字は下端以上の整数（EX8）
        // 回数が和の文字の導関数 f⁽ᵏ⁾(a) は、k の式に直した和で（文書 33）
        if let Some(e) = super::taylor::opened(c, var, args, body).filter(|_| sum) {
            return c.term(&e.map_err(Stop::NotFound)?);
        }
        let a = c.whole_end(lo, true)?;
        let range = [super::multiple::Step::Range(var.to_string(), super::limit::Point::Finite(Term::Num(Rat::from(a.clone()))), super::limit::Point::PlusInf)];
        if let Some(v) = if sum { nested_sum(c, var, &a, body) } else { None } {
            c.analytic = true;
            return v;
        }
        let t = c.under(var, assume::index_props(&a), |c| super::multiple::with_outer(&range, || c.symbol_body(var, body)))?;
        c.analytic = true;
        return if sum { super::infinite_sum::infinite_sum(&t, var, &a) } else { super::infinite_prod::infinite_prod(&t, var, &a) };
    }
    // 端が文字の和・積（数列の極限の中の Σ_{k=1}^{n}・Π_{k=1}^{n} など）は閉じた形（文書 8 の DM1・文書 19 の EL12）
    let (lo_t, hi_t) = (c.term(lo)?, c.term(hi)?);
    if !lo_t.is_number() || !hi_t.is_number() {
        // 閉じた形は、端が整数のときの式。整数でない所も動く文字（座標・微分や極限の変数・整数でないスライダー）では、階段の値と違う（bg1）
        if ![&lo_t, &hi_t].into_iter().all(|t| c.whole_letters(t)) {
            return Err(Stop::NotFound("端が整数とは限らない Σ・Π は、端が整数のときの閉じた形に直せません".into()));
        }
        // 差分の和 Σ (F(k+1) − F(k)) は、F(上端+1) − F(下端)（文書 41 の CG4）
        if let (true, Expr::Bin(BinOp::Sub, next, here)) = (sum, body) {
            let one = || Expr::Num(1.0);
            let k = Expr::Bin(BinOp::Add, Box::new(Expr::Var(var.into())), Box::new(one()));
            let symbolic = |c: &mut Converter, e: &Expr| c.under(var, Props::INTEGER, |c| c.symbol_body(var, e));
            if symbolic(c, next)? == symbolic(c, &crate::discrete::put(here, var, &k))? {
                let end = Expr::Bin(BinOp::Add, Box::new(hi.clone()), Box::new(one()));
                let (up, low) = (c.term(&crate::discrete::put(here, var, &end))?, c.term(&crate::discrete::put(here, var, lo))?);
                c.analytic = true;
                return Ok(sub(up, low));
            }
        }
        // 端のスライダーの値を入れて、1 項ずつ（スライダーが無ければ None）
        let one_by_one = |c: &mut Converter| {
            let params = c.params;
            let filled = |e: &Expr| e.substitute(&|v: &str| (v != var).then(|| params.get(v)).flatten().filter(|p| p.im == 0.0 && p.re.is_finite()).map(|p| Expr::Num(p.re)));
            let now = [filled(lo), filled(hi)];
            (now != [lo.clone(), hi.clone()]).then(|| finite_sum_or_prod(c, var, &now, &filled(body), sum))
        };
        let t = match c.under(var, Props::INTEGER, |c| c.symbol_body(var, body)) {
            // 番号を文字のままでは引けない中身（ベクトルの成分 $\sum_{i=1}^nv_i$）
            Err(Stop::NotFound(why)) => return one_by_one(c).unwrap_or(Err(Stop::NotFound(why))),
            t => t?,
        };
        c.analytic = true;
        // $\sum_{k=-n}^{n}$ の奇関数は、k と −k が打ち消す
        if sum && add(vec![lo_t.clone(), hi_t.clone()]).is_zero() && super::commands::expand(&add(vec![t.clone(), super::diff::subst(&t, var, &super::term::neg(Term::Sym(var.into())))])).is_zero() {
            return Ok(Term::zero());
        }
        let budget = super::Budget::new(super::DEFAULT_WORK);
        let closed = if sum {
            super::finite_sum::closed_form(&t, var, &lo_t, &hi_t, &budget).and_then(|v| v.ok_or_else(|| Stop::NotFound("Σ の閉じた形は見つかりません".into())))
        } else {
            super::finite_prod::closed_form(&t, var, &lo_t, &hi_t, &budget).and_then(|v| v.ok_or_else(|| Stop::NotFound("Π の閉じた形は見つかりません".into())))
        };
        // 閉じた形が文字の値で分かれる $\sum_{j=0}^{n-1}e^{2\pi ijk/n}$（n ∣ k なら n、ほかは 0）は、今の値で
        return match closed {
            Err(Stop::NotFound(why)) => one_by_one(c).unwrap_or(Err(Stop::NotFound(why))),
            r => r,
        };
    }
    let a = c.whole_end(lo, true)?;
    let b = c.whole_end(hi, false)?;
    let count = &b - &a + Int::ONE;
    // 番号の多項式の長い和は、1 項ずつ足さずに冪の和の公式で（$\sum_{i=1}^{n}\sum_{j=1}^{n}ij$ の中の和を、外の番号ごとに足し直さない）
    if sum && count > Int::from(SHORT_SUM) && polynomial_body(c, body, &mut vec![var.to_string()]) {
        let t = c.under(var, Props::INTEGER, |c| c.symbol_body(var, body))?;
        if let Some(cs) = super::solve::poly_in(&t, var) {
            return Ok(super::finite_sum::power_total(&cs, &a, &b));
        }
    }
    if count > Int::from(MAX_FINITE_TERMS) {
        // 上の端を文字にした閉じた形（long_sum.rs）
        if let Ok(t) = c.under(var, Props::INTEGER, |c| c.symbol_body(var, body)) {
            if let Some(v) = super::long_sum::total(&t, var, &a, &b, sum) {
                return Ok(v);
            }
        }
        return Err(Stop::NotFound("項が多すぎます（閉じた形はまだ計算できません）".into()));
    }
    let Ok(count) = i64::try_from(&count) else { return Err(Stop::NotFound("項が多すぎます".into())) };
    let mut parts = Vec::with_capacity(count.max(0) as usize);
    let mut k = a;
    for _ in 0..count.max(0) {
        parts.push(c.with_bound(var, Term::Num(Rat::from(k.clone())), |c| c.term(body))?);
        k += Int::ONE;
    }
    Ok(if sum { add(parts) } else { mul(parts) })
}

/// 評価の角括弧 [F]_a^b。
fn evaluation_difference(c: &mut Converter, var: &str, args: &[Expr], body: &Expr) -> Result<Term, Stop> {
    use super::limit::{limit, Lim, Point};
    let [lo, hi] = args else { return Err(Stop::NotFound("評価の角括弧に下端と上端を付けてください".into())) };
    // 変数は両端の値だけを取る: 両端が実数なら、その間の実数とみなしてよい（EX8）
    let ends = [lo, hi].map(|e| match e.infinity_sign() {
        Some(s) => Some(if s > 0 { Point::PlusInf } else { Point::MinusInf }),
        None => c.term(e).ok().map(Point::Finite),
    });
    let props = match ends.each_ref().map(|p| p.as_ref().and_then(|p| c.end_sign(p))) {
        [Some(a), Some(b)] => assume::interval_props(a, b),
        _ => Props::NONE,
    };
    let body = c.under(var, props, |c| c.symbol_body(var, body))?;
    let mut at = |bound: &Expr| {
        if let Some(sign) = bound.infinity_sign() {
            c.analytic = true;
            let point = if sign > 0 { Point::PlusInf } else { Point::MinusInf };
            return match limit(&body, var, &point, 0)? {
                Lim::Value(value) => Ok(value),
                _ => Err(Stop::NotExist("評価の端点で発散します".into())),
            };
        }
        let value = c.term(bound)?;
        super::diff::subst_checked(&body, var, &value)
            .map_err(|()| Stop::NotFound("評価の端点で 0 で割っています".into()))
    };
    Ok(sub(at(hi)?, at(lo)?))
}

/// 値がベクトル・行列なら成分ごとに `f` をかける（文書 41 の CG6）。値の無い成分があれば、その成分を言う
pub(crate) fn each_part(t: &Term, mut f: impl FnMut(&Term) -> Result<Term, Stop>) -> Result<Term, Stop> {
    let (cols, items) = match t {
        Term::Matrix(_, cols, v) => (*cols, v),
        Term::Tuple(v) => (1, v),
        t => return f(t),
    };
    let at = |k: usize, why: String| format!("{}: {why}", crate::expand::parts::place(k, cols));
    let mut out = Vec::with_capacity(items.len());
    for (k, u) in items.iter().enumerate() {
        out.push(match if u.is_zero() { Ok(Term::zero()) } else { f(&super::commands::expand(u)) } {
            Err(Stop::NotFound(why)) => return Err(Stop::NotFound(at(k, why))),
            Err(Stop::NotExist(why)) => return Err(Stop::NotExist(at(k, why))),
            r => r?,
        });
    }
    Ok(if let Term::Matrix(rows, cols, _) = t { Term::Matrix(*rows, *cols, out) } else { Term::Tuple(out) })
}

/// 積分 `@int(x) 項`（不定積分。IG0）・`@int(x, a, b) 項`（定積分。IG2）
fn integral_handler(c: &mut Converter, var: &str, args: &[Expr], body: &Expr) -> Result<Term, Stop> {
    match args {
        [] => {
            // 不定積分の変数には性質を付けない（`@at` で複素数の点に入れることがあるため）
            let f = c.under(var, Props::NONE, |c| c.symbol_body(var, body))?;
            c.analytic = true;
            if matches!(f, Term::Matrix(..) | Term::Tuple(_)) {
                // 文字の残る答えのまま出す
                c.matrix_function = true;
                c.matrix_notes.push("\\text{積分定数は省いた（成分ごとに、別の定数を足してよい）}".into());
                return each_part(&f, |u| {
                    let g = super::integrate::antiderivative_with(u, var, &c.assume)?.ok_or_else(|| Stop::NotFound("原始関数が見つかりません".into()))?;
                    // 微分して戻ることを、成分ごとに確かめる
                    match super::zero_test::derivative_is(&g, u, var) {
                        super::zero_test::Verdict::Zero => Ok(g),
                        _ => Err(Stop::NotFound("原始関数を微分して、元に戻ることを確かめられません".into())),
                    }
                });
            }
            let (g, rules) = super::integrate::antiderivative_traced(&f, var, &c.assume)?.ok_or_else(|| Stop::NotFound("原始関数が見つかりません".into()))?;
            c.antiderivative = Some((f, var.to_string()));
            c.integral_rules = rules;
            Ok(g)
        }
        [lo, hi] => {
            // 条件の値 [φ]・1_S の因子は、積分の範囲に移す。端の数の 4 重以上の累次積分は、箱の上の積分（mi1）
            if let Some(region) = crate::expand::as_region(var, lo, hi, body) {
                c.analytic = true;
                match super::multiple::region(c, &region) {
                    Err(Stop::NotFound(_)) => {}
                    r => return r,
                }
            }
            let bound = |c: &mut Converter, e: &Expr| -> Result<super::limit::Point, Stop> {
                Ok(match e {
                    Expr::Num(v) if v.is_infinite() => if *v > 0.0 { super::limit::Point::PlusInf } else { super::limit::Point::MinusInf },
                    Expr::Neg(a) if matches!(&**a, Expr::Num(v) if v.is_infinite()) => super::limit::Point::MinusInf,
                    other => super::limit::Point::Finite(c.term(other)?),
                })
            };
            let (a, b) = (bound(c, lo)?, bound(c, hi)?);
            // 変数は区間の中の実数（EX8。端が実数と分からなければ性質を付けない）
            let props = match (c.end_sign(&a), c.end_sign(&b)) {
                (Some(sa), Some(sb)) => assume::interval_props(sa, sb),
                _ => Props::NONE,
            };
            // 端が複素数なら、線分の上の積分。$\bar z$・$\lvert z\rvert$ のある中身も決まる
            if let (super::limit::Point::Finite(p), super::limit::Point::Finite(q)) = (&a, &b) {
                if p.is_number() && q.is_number() && (super::term::has_i(p) || super::term::has_i(q)) {
                    // 実数の区間の原始関数（ln|x| など）は、線分の上では使えない
                    return super::path_integral::segment(c, var, p, q, body)?.ok_or_else(|| Stop::NotFound("線分の上の複素積分は、この中身ではまだ厳密に計算できません".into()));
                }
            }
            // 中身の累次積分の内側は、端・中身にこの変数が残る（IG3。範囲を積んで、内側の答えを数を入れて確かめる）
            let range = [super::multiple::Step::Range(var.to_string(), a.clone(), b.clone())];
            let r = c.under(var, props, |c| {
                let f = super::multiple::with_outer(&range, || c.symbol_body(var, body))?;
                c.analytic = true;
                each_part(&f, |u| super::multiple::definite(u, var, &a, &b, &c.assume))
            });
            match r {
                // 場合分けの条件が積分の変数で変わる中身は、変わる点で区間を分けて
                Err(Stop::NotFound(why)) if why == NO_CASE => split_integral(c, var, &a, &b, props, body).unwrap_or(Err(Stop::NotFound(why))),
                // 書いた順で出なければ、領域の積分にして順を変えて試す
                Err(Stop::NotFound(_)) if !c.keep_order && matches!(body, Expr::Binder { op, args, .. } if op == "int" && args.len() == 2) => super::multiple::reordered(c, var, args, body).or(r),
                r => r,
            }
        }
        _ => Err(Stop::NotFound("積分の書き方はまだ厳密に計算できません".into())),
    }
}

/// 主値 `@pvint`・有限部分 `@fpint` の値
fn agreed_integral(c: &mut Converter, op: &str, var: &str, args: &[Expr], body: &Expr) -> Result<Term, Stop> {
    use crate::limits_state::{eval, State};
    let (defs, params) = c.context();
    let mut r = eval::Reader::new(defs, params);
    std::mem::swap(&mut r.c, c);
    let kept = std::mem::replace(&mut r.c.keep_order, true);
    let e = Expr::Binder { op: op.into(), var: var.into(), args: args.to_vec(), body: Box::new(body.clone()) };
    let s = r.state(&e);
    r.c.keep_order = kept;
    std::mem::swap(&mut r.c, c);
    c.analytic = true;
    match s? {
        State::Value(t) => Ok(t),
        s => Err(Stop::NotExist(s.reason())),
    }
}

/// 極限 `@lim(x, a) 項`・`@lim(x, a, ±1) 項`（片側）（文書 8 の LM1）
fn limit_handler(c: &mut Converter, var: &str, args: &[Expr], body: &Expr) -> Result<Term, Stop> {
    match limit_common(c, var, args, body, false) {
        // 跳びの前後の値 F(2−)（文書 41 の CG1）: 床・場合分けを決めた式で
        Err(Stop::NotFound(why)) if args.len() == 2 => match crate::expand::Expander::new(c.defs, c.params).one_sided(var, args, body) {
            Some(e) => c.term(&e),
            None => Err(Stop::NotFound(why)),
        },
        // $\lim_{R\to\infty}\int_{-R}^Rf\,dx$ は、広義積分が値を持てば、その値
        Err(Stop::NotFound(why)) if args.len() == 1 && args[0].infinity_sign() == Some(1) => match widened(var, body).or_else(|| endless_sums(c.defs, var, body)).map(|e| c.term(&e)) {
            Some(Ok(v)) => Ok(v),
            _ => Err(Stop::NotFound(why)),
        },
        found => found,
    }
}

/// 端が ±R だけに R を使う積分 $\int_{-R}^Rf\,dx$ の、R → ∞ とした広義積分
fn widened(var: &str, body: &Expr) -> Option<Expr> {
    let Expr::Binder { op, var: x, args, body: f } = body else { return None };
    let is_r = |e: &Expr| matches!(e, Expr::Var(n) if n == var);
    if op != "int" || args.len() != 2 || x == var || f.uses_var(var) || !args.iter().any(|a| a.uses_var(var)) {
        return None;
    }
    let ends = args
        .iter()
        .map(|a| match a {
            a if !a.uses_var(var) => Some(a.clone()),
            a if is_r(a) => Some(Expr::Num(f64::INFINITY)),
            Expr::Neg(a) if is_r(a) => Some(Expr::Neg(Box::new(Expr::Num(f64::INFINITY)))),
            _ => None,
        })
        .collect::<Option<Vec<_>>>()?;
    Some(Expr::Binder { op: op.clone(), var: x.clone(), args: ends, body: f.clone() })
}

/// 数列の極限 `@seqlim(n, ∞) 項`。関数の極限があれば数列の極限も同じ（無ければ、数列では分からないので「見つからない」）
fn seqlimit_handler(c: &mut Converter, var: &str, args: &[Expr], body: &Expr) -> Result<Term, Stop> {
    // 入れ子の … を書き直したもの（文書 19 の EL5）
    if let Some(r) = super::nest::seqlimit(c, var, body) {
        return r;
    }
    match limit_common(c, var, args, body, true) {
        Err(Stop::NotFound(why)) if args.first().is_some_and(|a| a.infinity_sign() == Some(1)) => match endless_sums(c.defs, var, body).map(|e| c.term(&e)) {
            Some(Ok(v)) => Ok(v),
            _ => Err(Stop::NotFound(why)),
        },
        found => found,
    }
}

/// 部分和の極限 $\lim_{N\to\infty}\sum_{n=1}^Na_n$ を、無限級数 $\sum_{n=1}^\infty a_n$ に（級数の和の定義）。部分和を決めた関数 $S(N,x)$ は開く。
/// $N$ が、和の上の端のほかに残れば None
pub(crate) fn endless_sums(defs: &crate::expand::Defs, var: &str, body: &Expr) -> Option<Expr> {
    let sequences = super::partial_sums::opened(defs, var, body);
    let body = sequences.as_ref().unwrap_or(body);
    // S(N,-1) を、定義の右辺に
    let opened = body.rewrite(&|e| {
        let Expr::Apply { name, primes: 0, args } = e else { return None };
        let Some(crate::expand::Def::Function { args: formal, body: inner, .. }) = defs.get(name) else { return None };
        let Expr::Binder { op, var: n, .. } = inner else { return None };
        // 渡した式の文字が、和の番号に捕まらないときだけ
        let free = formal.len() == args.len() && args.iter().all(|a| !a.uses_var(n)) && !formal.contains(n);
        (op == "sum" && free && args.iter().any(|a| a.uses_var(var))).then(|| inner.substitute(&|v| formal.iter().position(|f| f == v).map(|k| args[k].clone())))
    });
    let out = opened.rewrite(&|e| {
        let Expr::Binder { op, var: n, args, body } = e else { return None };
        let [lo, hi] = args.as_slice() else { return None };
        let partial = matches!(op.as_str(), "sum" | "prod") && n != var && !lo.uses_var(var) && hi.uses_var(var) && crate::judge::index_form(hi, var).is_some_and(|(s, _)| s == 1) && !body.uses_var(var);
        partial.then(|| Expr::Binder { op: op.clone(), var: n.clone(), args: vec![lo.clone(), Expr::Num(f64::INFINITY)], body: body.clone() })
    });
    (out != opened && !out.uses_var(var)).then_some(out)
}

/// 関数の上極限・下極限: 極限があればその値、振動していれば [`super::limit::swing`]
fn function_tail(c: &mut Converter, up: bool, var: &str, args: &[Expr], body: &Expr) -> Result<Term, Stop> {
    use super::limit::{swing, Lim, Point};
    let first = limit_common(c, var, args, body, false);
    let (Err(Stop::NotExist(_) | Stop::NotFound(_)), [target, rest @ ..]) = (&first, args) else { return first };
    let side = rest.first().map_or(0, |s| if s.is_minus_one() { -1 } else { 1 });
    let point = match target.infinity_sign() {
        Some(1) => Point::PlusInf,
        Some(_) => Point::MinusInf,
        None => Point::Finite(c.term(target)?),
    };
    c.near.push((var.to_string(), Nearby::Moves(point.clone(), side)));
    let t = c.under(var, Props::NONE, |c| c.symbol_body(var, body));
    c.near.pop();
    let t = t?;
    match swing(&t, var, &point, side).map(|(low, high)| if up { high } else { low }) {
        Some(Lim::Value(v)) => Ok(v),
        Some(Lim::PlusInf) => Err(Stop::NotExist("+∞ です".into())),
        Some(Lim::MinusInf) => Err(Stop::NotExist("−∞ です".into())),
        None => first,
    }
}

fn limit_common(c: &mut Converter, var: &str, args: &[Expr], body: &Expr, sequence: bool) -> Result<Term, Stop> {
    // 複素数と決めた変数: 共役・絶対値などがあれば、近づく向きで値が変わる（実軸の向きだけの計算では分からない）
    if var.starts_with(crate::derivatives::along::COMPLEX) && !crate::expand::analytic(body, var) {
        return Err(Stop::NotFound("複素数の変数の極限は、右下にはまだ書けません".into()));
    }
    // 集中する核・相似変換・番号を使う漸化式
    if let Some(Ok(v)) = super::limit_methods::limit_of(c, var, args, body) {
        return Ok(v);
    }
    match limit_plain(c, var, args, body, sequence) {
        // 場合分けの関数は、片側ずつ、近づく先のそばで当てはまる場合の式で（文書 41 の CG2）
        Err(Stop::NotFound(why)) if why == NO_CASE => {
            let (target, side) = match args {
                [t] => (t, 0),
                [t, s] => (t, if s.is_minus_one() { -1 } else { 1 }),
                _ => return Err(Stop::NotFound(why)),
            };
            let point = match target.infinity_sign() {
                Some(1) => super::limit::Point::PlusInf,
                Some(_) => super::limit::Point::MinusInf,
                None => super::limit::Point::Finite(c.term(target)?),
            };
            let both = side == 0 && target.infinity_sign().is_none();
            let mut one = |s: i32| {
                c.near.push((var.to_string(), Nearby::Moves(point.clone(), s)));
                let way = if target.infinity_sign().is_some() { vec![target.clone()] } else { vec![target.clone(), Expr::Num(f64::from(s))] };
                let r = limit_plain(c, var, &way, body, sequence);
                c.near.pop();
                r
            };
            if !both {
                return one(if side == 0 { 1 } else { side });
            }
            let (l, r) = (one(-1)?, one(1)?);
            if sub(l.clone(), r.clone()).is_zero() || super::ball::is_zero(&sub(l.clone(), r.clone()), &mut Vec::new()) == Some(true) {
                return Ok(r);
            }
            let tex = |t: &Term| super::latex::to_latex(t, &super::latex::Style::default());
            Err(Stop::NotExist(format!("左からは ${}$、右からは ${}$ に近づきます", tex(&l), tex(&r))))
        }
        r => r,
    }
}

/// 当てはまる場合の決まらない場合分けが、式の中に残っているか
fn undecided(t: &Term) -> bool {
    match t {
        Term::Num(_) | Term::Atom(_) | Term::Sym(_) => false,
        Term::Fn(f, _) if *f == crate::functions::Func::Piece => true,
        Term::Add(v) | Term::Mul(v) | Term::Fn(_, v) | Term::Tuple(v) | Term::List(v) | Term::Matrix(_, _, v) => v.iter().any(undecided),
        Term::Pow(b, e) => undecided(b) || undecided(e),
    }
}

/// 区間を分けて試す回数の上限
const SPLITS: usize = 24;

/// 場合分けのある中身の定積分: 条件が変数の 1 次式なら、条件の変わる点で区間を分け、当てはまる場合の式を区間ごとに積分して足す。
/// 変わる点には外の文字が残ってよい（$\int_0^1n\,\mathbf 1_{(0,1/n)}(x)\,dx$ の $1/n$）。その並びは、外の文字の近づき方（`near`）で決まる。
/// 分け切れなければ `None`
fn split_integral(c: &mut Converter, var: &str, a: &super::limit::Point, b: &super::limit::Point, props: Props, body: &Expr) -> Option<Result<Term, Stop>> {
    use super::limit::Point;
    let mut ends = vec![a.clone(), b.clone()];
    let mut sum = Vec::new();
    for _ in 0..SPLITS {
        let k = sum.len();
        let Some(q) = ends.get(k + 1).cloned() else { return Some(Ok(add(sum))) };
        let p = ends[k].clone();
        let (depth, kept) = (c.near.len(), c.turns.len());
        c.near.push((var.to_string(), Nearby::Between(p.clone(), q.clone())));
        let range = [super::multiple::Step::Range(var.to_string(), p.clone(), q.clone())];
        let r = c.under(var, props, |c| {
            let f = super::multiple::with_outer(&range, || c.symbol_body(var, body))?;
            c.analytic = true;
            if matches!(f, Term::Matrix(..) | Term::Tuple(_)) {
                return Err(Stop::NotFound("成分ごとの場合分けの積分は、まだ厳密に計算できません".into()));
            }
            super::multiple::definite(&f, var, &p, &q, &c.assume)
        });
        c.near.truncate(depth);
        let turn = c.turns[kept..].iter().find(|(v, _)| v == var).map(|(_, t)| t.clone());
        let mut n = 0;
        c.turns.retain(|(v, _)| {
            n += 1;
            n <= kept || v != var
        });
        match r {
            Ok(t) => sum.push(t),
            Err(Stop::NotFound(_)) => ends.insert(k + 1, Point::Finite(turn?)),
            Err(e) => return Some(Err(e)),
        }
    }
    None
}

/// 場合分けの、当てはまる場合が決まらない
const NO_CASE: &str = "記法 cases はまだ厳密に計算できません";

/// $\frac{\lfloor u\rfloor}v$ の $\frac1v\to0$ のとき、$\lvert\lfloor u\rfloor-u\rvert\le1$ なので、極限は $\frac uv$ と同じ（⌈ ⌉・四捨五入も）。項の和の中だけ
fn without_steps(t: Term, var: &str, point: &super::limit::Point, side: i32) -> Term {
    use crate::functions::Func;
    let step = |f: &Term| matches!(f, Term::Fn(Func::Floor | Func::Ceil | Func::Round, v) if v.len() == 1);
    match t {
        Term::Add(v) => add(v.into_iter().map(|t| without_steps(t, var, point, side)).collect()),
        Term::Mul(v) if v.iter().filter(|f| step(f)).count() == 1 => {
            let rest = mul(v.iter().filter(|f| !step(f)).cloned().collect());
            if !matches!(super::limit::limit(&rest, var, point, side), Ok(super::limit::Lim::Value(z)) if z.is_zero()) {
                return Term::Mul(v);
            }
            mul(v.into_iter().map(|f| match f {
                Term::Fn(Func::Floor | Func::Ceil | Func::Round, mut u) => u.remove(0),
                f => f,
            }).collect())
        }
        t => t,
    }
}

fn limit_plain(c: &mut Converter, var: &str, args: &[Expr], body: &Expr, sequence: bool) -> Result<Term, Stop> {
    use super::limit::{limit, Lim, Point};
    let main = crate::views::landau::theorems::main_part(var, args, body, c.params);
    let body = main.as_ref().unwrap_or(body);
    let (target, side) = match args {
        [t] => (t, 0),
        [t, s] => (t, if s.is_minus_one() { -1 } else { 1 }),
        _ => return Err(Stop::NotFound("極限の書き方が違います".into())),
    };
    let point = match target {
        Expr::Num(v) if v.is_infinite() => if *v > 0.0 { Point::PlusInf } else { Point::MinusInf },
        Expr::Neg(e) if matches!(&**e, Expr::Num(v) if v.is_infinite()) => Point::MinusInf,
        other => Point::Finite(c.term(other)?),
    };
    // 番号が端と中身の両方に入った和・積は、区分求積で（文書 33）
    if matches!(point, Point::PlusInf) {
        if let Some(r) = super::riemann::limit_of(c, var, body) {
            c.analytic = true;
            return r;
        }
        // 一様なノルム（上限）の極限
        if let Some(r) = super::uniform::limit_of(c, var, body) {
            c.analytic = true;
            return r;
        }
    }
    // n → ∞ は数列の極限（今の道と同じく、`@seqlim` か変数の名前が n）。添字は自然数、ほかは近づく先のそばの実数（EX8）
    let sequence = sequence || ((var == "n" || crate::expand::ends::counts(var, body)) && matches!(point, Point::PlusInf));
    let props = if sequence {
        Props::NATURAL
    } else {
        match &point {
            Point::PlusInf => assume::limit_props(Sign::Pos, true, side),
            Point::MinusInf => assume::limit_props(Sign::Neg, true, side),
            p => c.end_sign(p).map_or(Props::NONE, |s| assume::limit_props(s, false, side)),
        }
    };
    // 上端が変数の和（調和数）は漸近展開の分かる関数に（LM2）
    // （座標 x の和は階段で、なめらかな関数に直せない。bg1）
    let body = &if matches!(var, "x" | "y" | "z" | "t") { body.clone() } else { super::gruntz::asymptotic_sums(body, var) };
    // 中の積分の答えは、動く変数に近づく先のそばの数を入れて確かめる
    let near = super::multiple::near(var, &point, side);
    let t = c.under(var, props, |c| super::multiple::with_outer(&near, || c.symbol_body(var, body)))?;
    c.analytic = true;
    let t = without_steps(t, var, &point, side);
    // 値が行列の極限（文書 41 の CG2）は、成分ごとに
    let parts = match &t {
        Term::Matrix(_, _, v) | Term::Tuple(v) => Some(v),
        _ => None,
    };
    if let Some(items) = parts {
        let one = |u: &Term| match limit(&super::commands::expand(u), var, &point, side)? {
            Lim::Value(v) => Ok(v),
            _ => Err(Stop::NotExist("成分が発散します".into())),
        };
        let items = items.iter().map(one).collect::<Result<_, _>>()?;
        return Ok(if let Term::Matrix(rows, cols, _) = &t { Term::Matrix(*rows, *cols, items) } else { Term::Tuple(items) });
    }
    match limit(&t, var, &point, side) {
        Ok(Lim::Value(v)) => Ok(v),
        Ok(Lim::PlusInf) => Err(Stop::NotExist("+∞ に発散します".into())),
        Ok(Lim::MinusInf) => Err(Stop::NotExist("−∞ に発散します".into())),
        // sin(1/x) が和・積の中にある形（2x sin(1/x) − cos(1/x)）も、値の動く範囲が分かれば、極限は無いと言える
        Err(Stop::NotFound(r)) if !sequence && r.starts_with("振動") => match super::limit::swing(&t, var, &point, side) {
            Some((Lim::Value(a), Lim::Value(b))) if a == b => Ok(a),
            Some(_) => Err(Stop::NotExist(format!("振動します。{}", super::limit::swing_text(&t, var, &point, side).unwrap_or_default()))),
            None => Err(Stop::NotFound(r)),
        },
        Err(Stop::NotExist(r)) if !sequence && r.starts_with("振動") => {
            let swing = super::limit::swing_text(&t, var, &point, side);
            Err(Stop::NotExist(swing.map_or(r.clone(), |s| format!("{r}。{s}"))))
        }
        Err(Stop::NotExist(r)) if sequence => Err(Stop::NotFound(format!("関数の極限は存在しません（{r}）が、数列の極限は分かりません"))),
        Err(e) => Err(e),
    }
}

/// 上極限・下極限で調べる周期（番号を $n = pm + r$ の類に分ける）
const TAIL_PERIODS: [i64; 7] = [1, 2, 3, 4, 6, 8, 12];

/// 式に書いてある周期（$n\bmod7$ の 7・$\sin\frac{2\pi n}5$ の分母）の公倍数の 2 倍
fn own_period(body: &Expr, var: &str) -> Option<i64> {
    let found = std::cell::Cell::new(1i64);
    let add = |v: f64| {
        if v.fract() == 0.0 && (2.0..=30.0).contains(&v.abs()) {
            let (a, b) = (found.get(), v.abs() as i64);
            let (mut p, mut q) = (a, b);
            while q != 0 {
                (p, q) = (q, p % q);
            }
            found.set((a / p).saturating_mul(b));
        }
    };
    body.rewrite(&|x| {
        match x {
            Expr::Call(crate::functions::Func::Mod, a) if a.len() == 2 && a[0].uses_var(var) => if let Expr::Num(v) = &a[1] { add(*v) },
            Expr::Bin(BinOp::Div, a, b) if a.uses_var(var) => if let Expr::Num(v) = **b { add(v) },
            _ => {}
        }
        None
    });
    Some(found.get()).filter(|p| (3..=60).contains(p))
}

/// 番号を $n=pm+r$ とした類で決まる余り $(cn+d)\bmod q$（$q\mid cp$）を、その数に
fn settled_remainders(body: &Expr, var: &str, p: i64, r: i64) -> Expr {
    body.rewrite(&|x| {
        let Expr::Call(crate::functions::Func::Mod, a) = x else { return None };
        let [u, Expr::Num(q)] = a.as_slice() else { return None };
        if q.fract() != 0.0 || !(1.0..1e6).contains(q) || !u.uses_var(var) {
            return None;
        }
        let q = *q as i64;
        if let Some((c, d)) = crate::judge::index_form(u, var) {
            return (c * p % q == 0).then(|| Expr::Num((c * r + d).rem_euclid(q) as f64));
        }
        // 整数の係数の多項式は、q が p を割り切れば、番号の余りだけで決まる
        if p % q == 0 { remainder(u, var, r, q).map(|v| Expr::Num(v as f64)) } else { None }
    })
}

/// 整数の係数の多項式 `u` の、番号 `r` での値を `q` で割った余り
fn remainder(u: &Expr, var: &str, r: i64, q: i64) -> Option<i64> {
    let go = |e: &Expr| remainder(e, var, r, q);
    Some(match u {
        Expr::Num(v) if v.fract() == 0.0 && v.abs() < 1e9 => (*v as i64).rem_euclid(q),
        Expr::Var(v) if v == var => r.rem_euclid(q),
        Expr::Neg(a) => (-go(a)?).rem_euclid(q),
        Expr::Bin(BinOp::Add, a, b) => (go(a)? + go(b)?).rem_euclid(q),
        Expr::Bin(BinOp::Sub, a, b) => (go(a)? - go(b)?).rem_euclid(q),
        Expr::Bin(BinOp::Mul, a, b) => (go(a)? * go(b)?).rem_euclid(q),
        Expr::Bin(BinOp::Pow, a, k) => {
            let (a, k) = (go(a)?, if let Expr::Num(k) = **k { k } else { return None });
            if k.fract() != 0.0 || !(0.0..=64.0).contains(&k) {
                return None;
            }
            (0..k as i64).fold(1 % q, |v, _| v * a % q)
        }
        _ => return None,
    })
}

/// 上極限 `@limsup(n, ∞) 項`（`up`）・下極限 `@liminf`（#390）。
///
/// 番号を $n = pm + r$（$0 \le r < p$）の類に分け、どの類にも極限があれば、そのうちいちばん大きい（小さい）もの。
/// 有限個の部分列で全部の番号を覆うので、上極限は類ごとの極限の最大に等しい。関数の上極限は、極限があるときだけ
fn tail_limit(c: &mut Converter, up: bool, var: &str, args: &[Expr], body: &Expr) -> Result<Term, Stop> {
    use super::limit::{limit, Lim, Point};
    // 番号の文字で、n → ∞ のときが数の列（今の道 `limsup_value` と同じ）
    if !crate::expand::ends::numbered(var) || !matches!(args, [t] if t.infinity_sign() == Some(1)) {
        return function_tail(c, up, var, args, body);
    }
    c.analytic = true;
    let mut last = Stop::NotFound("上極限・下極限はまだ厳密に計算できません".into());
    let own = own_period(body, var);
    'period: for p in TAIL_PERIODS.into_iter().chain(own).chain(own.map(|p| 2 * p)) {
        let mut best: Option<Term> = None;
        let mut far = false;
        for r in 0..p {
            let index = add(vec![mul(vec![Term::int(p), Term::Sym(var.to_string())]), Term::int(r)]);
            let body = &settled_remainders(body, var, p, r);
            let t = c.under(var, Props::NATURAL, |c| {
                let t = c.with_bound(var, index, |c| c.term(body))?;
                Ok(assume::refine(&t, &c.assume))
            })?;
            let whole = limit(&t, var, &Point::PlusInf, 0).or_else(|e| {
                // 角 $\frac{2\pi(5m+r)}5$ は、開くと $2\pi m$ が消える
                let open = assume::refine(&super::commands::expand(&t), &assume::Assumptions::new().with(var, Props::NATURAL));
                if open == t { Err(e) } else { limit(&open, var, &Point::PlusInf, 0) }
            });
            match whole {
                Ok(Lim::Value(v)) => {
                    best = Some(match best {
                        Some(b) if larger(&v, &b)? != up => b,
                        _ => v,
                    });
                }
                Ok(end) => far |= matches!(end, Lim::PlusInf) == up,
                Err(e @ (Stop::NotExist(_) | Stop::NotFound(_))) => {
                    last = e;
                    continue 'period;
                }
                Err(e) => return Err(e),
            }
        }
        // 求める向きへ遠くへ行く類があるか、どの類も反対の向きへ行く
        return match best {
            Some(v) if !far => Ok(v),
            _ => Err(Stop::NotExist(if far == up { "+∞ です" } else { "−∞ です" }.into())),
        };
    }
    // 角が円周の上で稠密な番号の列（$\sin n$・$\cos\sqrt n$）
    let t = c.under(var, Props::NATURAL, |c| c.symbol_body(var, body));
    if let Some((low, high)) = t.ok().and_then(|t| super::dense::ends(&t, var)) {
        return match if up { high } else { low } {
            Lim::Value(v) => Ok(v),
            Lim::PlusInf => Err(Stop::NotExist("+∞ です".into())),
            Lim::MinusInf => Err(Stop::NotExist("−∞ です".into())),
        };
    }
    Err(match last {
        Stop::NotExist(r) => Stop::NotFound(format!("極限は存在しません（{r}）が、上極限・下極限は分かりません")),
        e => e,
    })
}

/// 実数の値 a が b より大きいか（等しければ false。見分けられなければ「見つからない」）
fn larger(a: &Term, b: &Term) -> Result<bool, Stop> {
    let diff = sub(a.clone(), b.clone());
    if let Some(q) = diff.as_rat() {
        return Ok(num::sign(q) > 0);
    }
    let unknown = || Stop::NotFound("極限の大小を見分けられません".into());
    let d = super::ball::value(&diff, 64).map_err(|_| unknown())?;
    let ((re, _), rad) = (d.to_f64(), d.rad.to_f64());
    if d.is_real() && re.abs() > 2.0 * rad {
        return Ok(re > 0.0);
    }
    // 違う形の同じ値（$\sin\frac{4\pi}7$ と $\sin\frac{18\pi}7$）
    if crate::limits_state::shown_zero(&diff) { Ok(false) } else { Err(unknown()) }
}

/// |u|′ = u u′/|u| を u が実数でない点で使うときの「見つからない」の文（#344）
const COMPLEX_ABS: &str = "実数でない値の絶対値の導関数は、まだ厳密に計算できません";

/// 肩・引数に、文字かスライダーが書いてあるか（$e^{tA}$。文字の無い $e^A$ は文書 35 の DT2）
fn has_letter(written: &Expr, m: &super::matrix::EMat) -> bool {
    let mut names = Vec::new();
    written.collect_vars(&mut names);
    names.iter().any(|n| !crate::expand::is_defined(n)) || !m.a.iter().all(Term::is_number)
}

/// $e^{tA}$・$A^{1/2}$・$A^{-1/2}$（文書 37 の LN4）: 値と次数
fn matrix_function(op: BinOp, written: &Expr, x: &Term, y: &Term) -> Result<Option<(super::matfun::Answer, usize)>, Stop> {
    use super::matfun::{apply, MatFn};
    use super::matrix::{inverse, EMat};
    if op != BinOp::Pow {
        return Ok(None);
    }
    let budget = Budget::new(super::DEFAULT_WORK);
    let wide = |t: &Term| EMat::of_term(t).filter(|m| m.cols > 1);
    if let (Term::Atom(Atom::E), Some(m)) = (x, wide(y)) {
        return if has_letter(written, &m) { Ok(Some((apply(&MatFn::Exp, &m, &budget)?, m.rows))) } else { Ok(None) };
    }
    let (Some(m), Some(k)) = (wide(x), y.as_rat()) else { return Ok(None) };
    let half = Term::rat(1, 2);
    if Some(k) == half.as_rat() {
        return Ok(Some((apply(&MatFn::Sqrt, &m, &budget)?, m.rows)));
    }
    if Some(k) == Term::rat(-1, 2).as_rat() {
        return Ok(Some((apply(&MatFn::Sqrt, &inverse(&m)?, &budget)?, m.rows)));
    }
    Ok(None)
}

/// 場合分けの節があるか
fn has_cases(e: &Expr) -> bool {
    let found = std::cell::Cell::new(false);
    e.rewrite(&|n| {
        found.set(found.get() || matches!(n, Expr::Op { op, .. } if op == "cases"));
        None
    });
    found.get()
}

/// 式が微分（`@diff`・`f′`）を含むか
pub(super) fn uses_derivative(e: &Expr) -> bool {
    let found = std::cell::Cell::new(false);
    let _ = e.rewrite(&|node| {
        match node {
            Expr::Binder { op, .. } if op == "diff" => found.set(true),
            Expr::Apply { primes, .. } if *primes > 0 => found.set(true),
            Expr::Prime { .. } => found.set(true),
            _ => {}
        }
        None
    });
    found.get()
}

/// 微分 `@diff(x) 項`・`@diff(x, k) 項`（文書 8 の DF0）
/// $\frac{d^k}{dx^k}\sum_{m\ge a}t(m,x)$ の $x=v$ での値。中身が ∞ までの和（か、そういう定義の呼び出し）でなければ None。
///
/// 閉じた形の和が求まる項（有理式 × 等比、階乗）は、微分した級数が点の近くで一様に収束するので、項ごとに微分してよい。
/// もとの級数が点で発散すれば、導関数も無い（$\sum\frac1{m+x}$ は、項ごとの微分だけなら収束する）
fn differentiated_series(c: &mut Converter, var: &str, k: u32, body: &Expr, v: &Term) -> Option<Result<Term, Stop>> {
    let mut body = body.clone();
    for _ in 0..8 {
        let Expr::Apply { name, primes: 0, args } = &body else { break };
        let ([Expr::Var(x)], Some(crate::expand::Def::Function { args: own, body: inside })) = (args.as_slice(), c.defs.get(name)) else { return None };
        let ([p], true) = (own.as_slice(), x == var) else { return None };
        if inside.uses_var(var) && p != var {
            return None;
        }
        body = inside.substitute(&|n: &str| (n == p).then(|| Expr::Var(var.to_string())));
    }
    let Expr::Binder { op, var: m, args, body: t } = &body else { return None };
    let [lo, hi] = args.as_slice() else { return None };
    if op != "sum" || m == var || hi.infinity_sign() != Some(1) || lo.infinity_sign().is_some() || lo.uses_var(var) {
        return None;
    }
    let a = c.whole_end(lo, true).ok()?;
    let props = assume::index_props(&a);
    let found = c.under(var, Props::NONE, |c| c.under(m, props, |c| c.with_bound(var, Term::Sym(var.to_string()), |c| c.symbol_body(m, t))));
    let term = match found {
        Ok(t) => t,
        Err(e) => return Some(Err(e)),
    };
    let sum = |t: &Term| match super::diff::subst_checked(t, var, v) {
        Ok(t) => super::infinite_sum::infinite_sum(&t, m, &a),
        Err(()) => Err(Stop::NotFound("0 で割っています".into())),
    };
    if let Err(Stop::NotExist(why)) = sum(&term) {
        return Some(Err(Stop::NotExist(format!("微分する前の級数が収束しないので、導関数はありません（{why}）"))));
    }
    let mut d = term;
    for _ in 0..k {
        d = match super::diff::diff(&d, var) {
            Ok(d) => d,
            Err(e) => return Some(Err(e)),
        };
    }
    Some(sum(&d))
}

fn derivative(c: &mut Converter, var: &str, args: &[Expr], body: &Expr) -> Result<Term, Stop> {
    let k = match args {
        [] => 1,
        [k] => {
            let k = c.integer(k, "微分の回数")?;
            u32::try_from(&k).ok().filter(|k| *k <= 8).ok_or_else(|| Stop::NotFound("微分の回数は 0〜8 にしてください".into()))?
        }
        _ => return Err(Stop::NotFound("微分の書き方が違います".into())),
    };
    // スライダーの文字で微分する行 $\frac{d}{dt}\int_t^{2t}$（文書 41 の CG3）: 導関数を作ってから、今の値を入れる
    let now = if c.keep_params || c.lookup(var).is_some() { None } else { c.params.get(var).filter(|v| v.im == 0.0).and_then(|v| num::rat_of_literal(v.re)).map(Term::Num) };
    // 定義 g(x)=(d/dx)f(x) の中では、x にもう渡した値がある。文字のまま微分してから、その値を入れる（jacobianof と同じ）
    let given = c.lookup(var).filter(|v| *v != Term::Sym(var.to_string()));
    let around = now.as_ref().map(|v| super::multiple::near(var, &super::limit::Point::Finite(v.clone()), 0)).unwrap_or_default();
    // 微分の変数には性質を付けない（`@at` で複素数の点に入れることがあるため。EX8）
    let read = |c: &mut Converter| c.under(var, Props::NONE, |c| super::multiple::with_outer(&around, || c.with_bound(var, Term::Sym(var.to_string()), |c| c.term(body))));
    let t = match read(c) {
        // 原始関数の無い積分は、積分を開かずに微分する
        Err(Stop::NotFound(why)) if k == 1 && matches!(body, Expr::Binder { op, args, .. } if op == "int" && args.len() == 2) => {
            let d = c.under(var, Props::NONE, |c| super::multiple::with_outer(&around, || super::multiple::moving_ends(c, var, body, now.as_ref())));
            c.analytic = true;
            return match (d, &now) {
                (Ok(d), Some(v)) => super::diff::subst_checked(&d, var, v).map_err(|()| Stop::NotFound("0 で割っています".into())),
                (Ok(d), None) => Ok(d),
                (Err(Stop::NotFound(_)), _) => Err(Stop::NotFound(why)),
                (Err(e), _) => Err(e),
            };
        }
        // 文字のままでは閉じない級数 $\frac{d}{dx}\sum_m\frac{(-1)^m}{(m+x)^2}$ の点での値は、項ごとに微分して点を入れた級数の和
        Err(Stop::NotFound(why)) => {
            return match now.or(given).map(|v| differentiated_series(c, var, k, body, &v)) {
                Some(Some(r)) => {
                    c.analytic = true;
                    r
                }
                _ => Err(Stop::NotFound(why)),
            };
        }
        r => r?,
    };
    let mut d = t;
    for _ in 0..k {
        d = match &d {
            // ブール関数の微分は、0・1 を入れた値の ⊕（文書 32 の BA1）
            Term::Fn(f, _) if crate::value_logic::is_op(*f) => {
                call(crate::functions::Func::BXor, vec![super::diff::subst(&d, var, &Term::zero()), super::diff::subst(&d, var, &Term::one())])
            }
            _ => super::diff::diff(&d, var)?,
        };
    }
    c.analytic = true;
    if let Some(v) = now.or(given).filter(|_| super::integrate::has(&d, var)) {
        return super::diff::subst_checked(&d, var, &v).map_err(|()| Stop::NotFound("0 で割っています".into()));
    }
    Ok(d)
}

/// 書いた数とは思えない、桁の多い小数があるか（数値で計算した答え）
pub(crate) fn rounded_numbers(e: &Expr) -> bool {
    matches!(e, Expr::Num(v) if (v * 1e6).fract() != 0.0) || crate::ellipsis::children(e).into_iter().any(rounded_numbers)
}

/// 値がちょうど整数に当たるか（床関数の引数。f64 では、どちら側か決まらない）
fn lands_on_integer(t: &Term) -> bool {
    t.is_number() && super::ball::value(t, 64).is_ok_and(|b| {
        let v = b.to_f64().0;
        (v - v.round()).abs() <= 1e-12 * v.abs().max(1.0)
    })
}

/// 行列・ベクトルの四則（どちらかが行列か組のとき。両方スカラーなら None）
fn linear_bin(op: BinOp, x: &Term, y: &Term) -> Result<Option<Term>, Stop> {
    use super::matrix::{self as m, EMat};
    let (mx, my) = (EMat::of_term(x), EMat::of_term(y));
    if mx.is_none() && my.is_none() {
        return Ok(None);
    }
    // 同じ長さのベクトルの積 u·v は内積（描く道と同じ。文書 30 の NX2）
    if let (BinOp::Mul, Some(a), Some(b)) = (op, &mx, &my) {
        if a.cols != b.rows && a.cols.min(a.rows) == 1 && b.cols.min(b.rows) == 1 && a.a.len() == b.a.len() {
            return Ok(Some(add(a.a.iter().zip(&b.a).map(|(p, q)| mul(vec![p.clone(), q.clone()])).collect())));
        }
    }
    let r = match (op, mx, my) {
        (BinOp::Add, Some(a), Some(b)) => m::add_m(&a, &b)?,
        (BinOp::Sub, Some(a), Some(b)) => m::add_m(&a, &m::scale(&Term::int(-1), &b))?,
        (BinOp::Mul, Some(a), Some(b)) if a.cols == b.rows => m::mul_m(&a, &b)?,
        // 組 × 正方行列は、組を横の並びと読む（今の道の `expand/linalg.rs` と同じ）
        (BinOp::Mul, Some(a), Some(b)) if a.cols == 1 && a.rows == b.rows && b.rows == b.cols => m::mul_m(&a.transpose(), &b)?.transpose(),
        (BinOp::Mul, Some(a), None) => m::scale(y, &a),
        (BinOp::Mul, None, Some(b)) => m::scale(x, &b),
        (BinOp::Div, Some(a), None) => m::scale(&pow(y.clone(), Term::int(-1)), &a),
        // 行列の指数関数 e^A
        (BinOp::Pow, None, Some(a)) if *x == Term::Atom(Atom::E) && a.cols > 1 => m::exponential(&a)?,
        (BinOp::Pow, Some(a), None) if a.rows == a.cols && a.cols > 1 => {
            let k = y.as_rat().and_then(super::num::as_int).and_then(|k| i64::try_from(&k).ok()).ok_or_else(|| Stop::NotFound("行列のべきは整数にしてください".into()))?;
            m::power(&a, k)?
        }
        _ => return Ok(None),
    };
    Ok(Some(r.into_term()))
}

fn short(e: &Expr) -> String {
    let s = format!("{e:?}");
    s.chars().take(40).collect()
}


/// 成分ごとの共役
fn conjugated(m: &super::matrix::EMat) -> super::matrix::EMat {
    super::matrix::EMat { rows: m.rows, cols: m.cols, a: m.a.iter().map(|t| call(crate::functions::Func::Conj, vec![t.clone()])).collect() }
}

/// $\sum_{n=0}^\infty\frac{A^n}{n!}$ の $A$（$\frac1{n!}A^n$ とも書く）
fn exponential_series<'a>(var: &str, args: &[Expr], body: &'a Expr) -> Option<&'a Expr> {
    let index = |e: &Expr| matches!(e, Expr::Var(n) if n == var);
    // 解析器は n! を Γ(n+1) と読む
    let factorial = |e: &Expr| matches!(e, Expr::Call(crate::functions::Func::Gamma, a) if matches!(a.as_slice(), [Expr::Bin(BinOp::Add, n, one)] if index(n) && **one == Expr::Num(1.0)));
    let power = |e: &'a Expr| if let Expr::Bin(BinOp::Pow, a, n) = e { (index(n) && !a.uses_var(var)).then_some(&**a) } else { None };
    let [Expr::Num(0.0), end] = args else { return None };
    matches!(end, Expr::Num(v) if v.is_infinite() && *v > 0.0).then_some(())?;
    match body {
        Expr::Bin(BinOp::Div, a, b) if factorial(b) => power(a),
        Expr::Bin(BinOp::Mul, a, b) => match &**a {
            Expr::Bin(BinOp::Div, one, f) if **one == Expr::Num(1.0) && factorial(f) => power(b),
            _ => None,
        },
        _ => None,
    }
}

/// 平面の関数の ∇f は、3 つ目の成分が 0 の組になる。2 成分の組との和・差・内積では、その 0 を外してそろえる
fn leveled(op: BinOp, x: Term, y: Term) -> (Term, Term) {
    let flat = |v: &[Term]| v.len() == 3 && v[2].is_zero();
    match (x, y) {
        (Term::Tuple(mut a), Term::Tuple(b)) if b.len() == 2 && flat(&a) && matches!(op, BinOp::Add | BinOp::Sub | BinOp::Mul) => {
            a.truncate(2);
            (Term::Tuple(a), Term::Tuple(b))
        }
        (Term::Tuple(a), Term::Tuple(mut b)) if a.len() == 2 && flat(&b) && matches!(op, BinOp::Add | BinOp::Sub | BinOp::Mul) => {
            b.truncate(2);
            (Term::Tuple(a), Term::Tuple(b))
        }
        (x, y) => (x, y),
    }
}
