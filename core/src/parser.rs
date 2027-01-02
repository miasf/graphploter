//! 数式の文字列を構文木 (AST) に変換する。
//!
//! Desmos のように書きやすくするため、次の書き方を許す:
//! - 暗黙の掛け算: `2x`, `xy`, `2sin(x)`, `(x+1)(x-1)`
//! - 括弧なしの関数呼び出し: `sin x`, `sin^2 x`  (= (sin x)^2)
//! - 定数: `pi` / `π`, `e`, `i`（虚数単位）
//!
//! 数学の記法（計画 `docs/plan-math-notation.md` の 2.2）のための書き方も読む。どれも今までの式では使えなかった文字なので、
//! 今までの式の読み方は変わらない:
//! - `@名前`: 新しい演算子（`@sum(n, 1, 10) 項` のように束縛する変数を持つもの、`@det(A)` のように関数の形のもの）
//! - `{名前}`: 2 文字以上の名前の変数 1 つ（`{alpha}`・`{vec_v}`）
//! - `名前'`: プライム。定義された関数の名前なら導関数の呼び出し `f'(x)`、それ以外は `x'`（常微分方程式）
//! - `名前_(式)`: 数字でない添字（数列の項 `a_(n+1)`）。数字だけの添字 `w_2` は今までどおり変数 `w2`
//! - `⟦a, b; c, d⟧`: 行列（`,` で列、`;` で行を区切る）
//! - `×`: 外積・直積。スカラーどうしなら掛け算（展開の段 `expand.rs` で決める）
//!
//! 定義された関数の名前（[`parse_with`] の `names`）の直後に `(` があれば、掛け算ではなく呼び出し [`Expr::Apply`] にする。
//! 新しい節は、展開の段（`expand.rs`）で今までの節だけの式に直してから、命令列にする

use crate::functions::Func;
use std::fmt;

mod lexed;
pub use lexed::asked as lexed_asked;

mod answers;
/// 分割・リーマン和・測度の書き方（文書 28 の RL0）
mod at_point;
mod discrete;
pub(crate) use at_point::{coordinates_of, differentiated_call, point_by_components};

/// 回数が式の導関数 $f^{(k)}(a)$ の節（引数は、呼び出し f(a) と回数 k）
pub(crate) const ORDERED_DERIVATIVE: &str = "nthdiff";

pub(crate) mod notation;
pub use notation::{MEASURE, NODE, PARTITION};

/// リストの出どころ: 名前を付けたリスト `L=[1,2,3]` を展開したものなら、その名前（中身が式で、リストが 2 つ以上あれば番号も）。
/// 行にそのまま書いたリストは None（`([1,2],[1,2])` は 4 点、`(L,L)` は 2 点）
pub type Origin = Option<std::sync::Arc<str>>;

/// [`Expr::collect_vars`] の集め先。名前が多くなったら、もうある名前かを表で見る
struct Gathered<'a> {
    list: &'a mut Vec<String>,
    seen: std::collections::HashSet<String>,
}

impl Gathered<'_> {
    fn add(&mut self, v: &String) {
        const FEW: usize = 16;
        if self.list.len() > FEW {
            if self.seen.is_empty() {
                self.seen = self.list.iter().cloned().collect();
            }
            if !self.seen.contains(v) {
                self.seen.insert(v.clone());
                self.list.push(v.clone());
            }
        } else if !self.list.contains(v) {
            self.list.push(v.clone());
        }
    }
}

/// 構文木のノード
#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Num(f64),
    /// 名前付き定数 (pi, e, i)
    Const(Constant),
    Var(String),
    Neg(Box<Expr>),
    Bin(BinOp, Box<Expr>, Box<Expr>),
    Call(Func, Vec<Expr>),
    /// 組 (a, b, c)。媒介変数表示の点を表す
    Tuple(Vec<Expr>),
    /// リスト [a, b, …]。媒介変数表示の中で使うと、要素ごとに図形をまとめて描く。
    /// 2 つ目は出どころ（[`Origin`]）: 同じ出どころのリストが 1 つの式に 2 回以上あれば、番号どうしを対応させる
    List(Vec<Expr>, Origin),
    // ---- ここから下は、展開の段（`expand.rs`）で消える節。命令列にはならない ----
    /// 定義された関数の呼び出し `f(a, b)`。`primes` はプライムの数（`f''(x)` なら 2）
    Apply { name: String, primes: u8, args: Vec<Expr> },
    /// 変数を束縛する演算子 `@sum(n, 1, 10) 項`。`args` は束縛する変数の後の引数（範囲など）、`body` は中身
    Binder { op: String, var: String, args: Vec<Expr>, body: Box<Expr> },
    /// 束縛する変数の無い演算子 `@det(A)`・`@grad 項`、外積 `a × b`（`op` は "cross"）
    Op { op: String, args: Vec<Expr> },
    /// 行列 `⟦a, b; c, d⟧`。`items` は行の順に並べた成分（rows × cols 個）
    Matrix { rows: usize, cols: usize, items: Vec<Expr> },
    /// 数字でない添字 `a_(n+1)`
    Index { name: String, index: Box<Expr> },
    /// 呼び出しでないプライム `x'`・`y''`
    Prime { name: String, order: u8 },
    /// 条件（論理式）。集合の上の総和 `@sumset(n; 条件) 項` の条件を持つ
    Cond(Box<Formula>),
    /// 文字列 `"F+F--F+F"`（LaTeX の `\text{F+F--F+F}`。文書 3 の I0）。`@lsystem` の引数でだけ使え、
    /// 展開の段（[`crate::expand::expand`]）に来たら「文字列はここでは使えません」
    Text(String),
}

impl Expr {
    /// 出どころの無いリスト
    pub fn list(items: Vec<Expr>) -> Expr {
        Expr::List(items, None)
    }

    pub(crate) fn infinity_sign(&self) -> Option<i32> {
        match self {
            Expr::Num(v) if v.is_infinite() => Some(if v.is_sign_positive() { 1 } else { -1 }),
            Expr::Neg(e) => e.infinity_sign().map(|sign| -sign),
            _ => None,
        }
    }

    pub(crate) fn is_minus_one(&self) -> bool {
        matches!(self, Expr::Num(n) if *n == -1.0)
            || matches!(self, Expr::Neg(x) if matches!(**x, Expr::Num(n) if n == 1.0))
    }

    /// 式の中で使われている変数名を集める（重複なし、出てきた順）
    pub fn collect_vars(&self, out: &mut Vec<String>) {
        self.gather(&mut Gathered { list: out, seen: Default::default() });
    }

    fn gather(&self, out: &mut Gathered) {
        match self {
            Expr::Var(v) => {
                out.add(v);
            }
            Expr::Num(_) | Expr::Const(_) | Expr::Text(_) => {}
            Expr::Neg(a) => a.gather(out),
            Expr::Bin(_, a, b) => {
                a.gather(out);
                b.gather(out);
            }
            Expr::Call(_, args) | Expr::Tuple(args) | Expr::List(args, ..) => {
                args.iter().for_each(|a| a.gather(out))
            }
            // 入れ子の … の書き直し（文書 19 の EL3）の穴 #T と周期の番号 #j は、この節が束縛する
            Expr::Op { op, args } if op == crate::nest::OP => {
                let mut inner = Vec::new();
                args.iter().for_each(|a| a.collect_vars(&mut inner));
                for v in inner {
                    if v != crate::nest::HOLE && v != crate::nest::INDEX {
                        out.add(&v);
                    }
                }
            }
            // 点での値 `@at(式, x, 1, y, 2)` の x・y は、この節が束縛する（f_x(1,2) は数）
            Expr::Op { op, args } if op == "at" && at_point::bound_letters(args).next().is_some() => {
                let mut inner = Vec::new();
                args[0].collect_vars(&mut inner);
                inner.retain(|v| !at_point::bound_letters(args).any(|l| l == v));
                args[1..].iter().skip(1).step_by(2).for_each(|p| p.collect_vars(&mut inner));
                inner.iter().for_each(|v| out.add(v));
            }
            // 集合の上の Σ・Π の点ごとの節（BF17）の添字の内部の名前は、この節が束縛する
            Expr::Op { op, args } if op == crate::pointwise::series::SET_OP => {
                let locals = crate::pointwise::series::set_locals(args);
                let mut inner = Vec::new();
                args.iter().for_each(|a| a.collect_vars(&mut inner));
                for v in inner {
                    if !locals.contains(&v.as_str()) {
                        out.add(&v);
                    }
                }
            }
            // 部分集合を動く Σ_{J ⊆ S} の J は、この節が束縛する（前は主張の行で、J に数 0.8 を入れて調べた。検算 qa6）
            Expr::Op { op, args } if (op == SUBSET_SUM || op == SUBSET_PRODUCT) && matches!(args.first(), Some(Expr::Var(_))) => {
                let mut inner = Vec::new();
                args[1..].iter().for_each(|a| a.collect_vars(&mut inner));
                inner.into_iter().filter(|v| args[0] != Expr::Var(v.clone())).for_each(|v| out.add(&v));
            }
            Expr::Apply { args, .. } | Expr::Op { args, .. } => args.iter().for_each(|a| a.gather(out)),
            Expr::Matrix { items, .. } => items.iter().for_each(|a| a.gather(out)),
            Expr::Index { index, .. } => index.gather(out),
            // x' は x の導関数で、x そのものではないので、変数として数えない
            Expr::Prime { .. } => {}
            Expr::Cond(f) => {
                let mut inner = Vec::new();
                f.collect_vars(&mut inner);
                inner.iter().for_each(|v| out.add(v));
            }
            Expr::Binder { op, args, body, .. } if !binds(op) => {
                args.iter().for_each(|a| a.gather(out));
                body.gather(out);
            }
            Expr::Binder { var, args, body, .. } => {
                args.iter().for_each(|a| a.gather(out));
                // 束縛する変数は、中身の中では外の同じ名前を隠す（外へは出さない）
                let mut inner = Vec::new();
                body.collect_vars(&mut inner);
                for v in inner {
                    if v != *var {
                        out.add(&v);
                    }
                }
            }
        }
    }

    /// 変数を置き換えた式を作る。`f` が Some を返した変数は、その式に置き換える
    pub fn substitute(&self, f: &dyn Fn(&str) -> Option<Expr>) -> Expr {
        match self {
            Expr::Var(v) => f(v).unwrap_or_else(|| self.clone()),
            Expr::Num(_) | Expr::Const(_) | Expr::Text(_) => self.clone(),
            Expr::Neg(a) => Expr::Neg(Box::new(a.substitute(f))),
            Expr::Bin(o, a, b) => Expr::Bin(*o, Box::new(a.substitute(f)), Box::new(b.substitute(f))),
            Expr::Call(g, args) => Expr::Call(*g, args.iter().map(|a| a.substitute(f)).collect()),
            Expr::Tuple(args) => Expr::Tuple(args.iter().map(|a| a.substitute(f)).collect()),
            Expr::List(args, from) => Expr::List(args.iter().map(|a| a.substitute(f)).collect(), from.clone()),
            Expr::Apply { name, primes, args } => {
                Expr::Apply { name: name.clone(), primes: *primes, args: args.iter().map(|a| a.substitute(f)).collect() }
            }
            Expr::Op { op, args } if op == "sumset" || op == "prodset" => {
                let args = crate::bound::apart_from(args, f);
                Expr::Op { op: op.clone(), args: args.iter().map(|a| a.substitute(f)).collect() }
            }
            Expr::Op { op, args } => Expr::Op { op: op.clone(), args: args.iter().map(|a| a.substitute(f)).collect() },
            Expr::Matrix { rows, cols, items } => {
                Expr::Matrix { rows: *rows, cols: *cols, items: items.iter().map(|a| a.substitute(f)).collect() }
            }
            Expr::Index { name, index } => Expr::Index { name: name.clone(), index: Box::new(index.substitute(f)) },
            Expr::Prime { .. } => self.clone(),
            Expr::Cond(c) => Expr::Cond(Box::new(crate::logic::substitute(c, f))),
            // 微分・差分の変数は束縛しない（結果はその変数の式）。名前の置き換え（変数 → 変数）なら一緒に変える
            Expr::Binder { op, var, args, body } if !binds(op) && !matches!(f(var), Some(Expr::Var(_)) | None) => {
                let inner = |v: &str| if v == var { None } else { f(v) };
                Expr::Binder {
                    op: op.clone(),
                    var: var.clone(),
                    args: args.iter().map(|a| a.substitute(f)).collect(),
                    body: Box::new(body.substitute(&inner)),
                }
            }
            Expr::Binder { op, var, args, body } if !binds(op) => {
                let var = match f(var) {
                    Some(Expr::Var(new)) => new,
                    _ => var.clone(),
                };
                Expr::Binder { op: op.clone(), var, args: args.iter().map(|a| a.substitute(f)).collect(), body: Box::new(body.substitute(f)) }
            }
            Expr::Binder { op, var, args, body } => {
                // 中身の中の束縛する変数は置き換えない（外の同じ名前を隠している）
                let inner = |v: &str| if v == var { None } else { f(v) };
                Expr::Binder {
                    op: op.clone(),
                    var: var.clone(),
                    args: args.iter().map(|a| a.substitute(f)).collect(),
                    body: Box::new(body.substitute(&inner)),
                }
            }
        }
    }

    /// 節を置き換えた式を作る。`f` が Some を返した節は、その式に置き換える（中は見ない）。
    /// 束縛する変数は気にしない（プライム `x'` を変数に置き換えるのに使う）
    pub fn rewrite(&self, f: &dyn Fn(&Expr) -> Option<Expr>) -> Expr {
        if let Some(e) = f(self) {
            return e;
        }
        let all = |v: &[Expr]| v.iter().map(|a| a.rewrite(f)).collect::<Vec<_>>();
        match self {
            Expr::Num(_) | Expr::Const(_) | Expr::Var(_) | Expr::Prime { .. } | Expr::Cond(_) | Expr::Text(_) => self.clone(),
            Expr::Neg(a) => Expr::Neg(Box::new(a.rewrite(f))),
            Expr::Bin(o, a, b) => Expr::Bin(*o, Box::new(a.rewrite(f)), Box::new(b.rewrite(f))),
            Expr::Call(g, args) => Expr::Call(*g, all(args)),
            Expr::Tuple(args) => Expr::Tuple(all(args)),
            Expr::List(args, from) => Expr::List(all(args), from.clone()),
            Expr::Apply { name, primes, args } => Expr::Apply { name: name.clone(), primes: *primes, args: all(args) },
            Expr::Op { op, args } => Expr::Op { op: op.clone(), args: all(args) },
            Expr::Matrix { rows, cols, items } => Expr::Matrix { rows: *rows, cols: *cols, items: all(items) },
            Expr::Index { name, index } => Expr::Index { name: name.clone(), index: Box::new(index.rewrite(f)) },
            Expr::Binder { op, var, args, body } => {
                Expr::Binder { op: op.clone(), var: var.clone(), args: all(args), body: Box::new(body.rewrite(f)) }
            }
        }
    }

    /// 式の中のプライム `x'`・`y''` の (名前, 階数)
    pub fn primes(&self) -> Vec<(String, u8)> {
        let out = std::cell::RefCell::new(Vec::new());
        self.rewrite(&|e| {
            if let Expr::Prime { name, order } = e {
                out.borrow_mut().push((name.clone(), *order));
            }
            None
        });
        out.into_inner()
    }

    /// 式の中で使われている変数名か調べる
    pub fn uses_var(&self, name: &str) -> bool {
        match self {
            Expr::Var(v) => v == name,
            Expr::Num(_) | Expr::Const(_) | Expr::Text(_) => false,
            Expr::Neg(a) => a.uses_var(name),
            Expr::Bin(_, a, b) => a.uses_var(name) || b.uses_var(name),
            Expr::Call(_, args) | Expr::Tuple(args) | Expr::List(args, ..) => args.iter().any(|a| a.uses_var(name)),
            Expr::Op { op, args } if op == crate::nest::OP => {
                name != crate::nest::HOLE && name != crate::nest::INDEX && args.iter().any(|a| a.uses_var(name))
            }
            Expr::Op { op, args } if op == crate::pointwise::series::SET_OP => {
                !crate::pointwise::series::set_locals(args).contains(&name) && args.iter().any(|a| a.uses_var(name))
            }
            Expr::Op { op, args } if op == "at" && at_point::bound_letters(args).next().is_some() => {
                args[1..].iter().skip(1).step_by(2).any(|p| p.uses_var(name)) || !at_point::bound_letters(args).any(|l| l == name) && args[0].uses_var(name)
            }
            Expr::Apply { args, .. } | Expr::Op { args, .. } => args.iter().any(|a| a.uses_var(name)),
            Expr::Matrix { items, .. } => items.iter().any(|a| a.uses_var(name)),
            Expr::Index { index, .. } => index.uses_var(name),
            Expr::Prime { .. } => false,
            Expr::Cond(f) => {
                let mut vs = Vec::new();
                f.collect_vars(&mut vs);
                vs.iter().any(|v| v == name)
            }
            Expr::Binder { op, var, args, body } if !binds(op) => var == name || args.iter().any(|a| a.uses_var(name)) || body.uses_var(name),
            Expr::Binder { var, args, body, .. } => args.iter().any(|a| a.uses_var(name)) || (var != name && body.uses_var(name)),
        }
    }

    /// 展開の段（`expand.rs`）で消える節（[`Expr::Apply`] など）を含むか
    pub fn has_notation(&self) -> bool {
        match self {
            Expr::Num(_) | Expr::Const(_) | Expr::Var(_) => false,
            Expr::Neg(a) => a.has_notation(),
            Expr::Bin(_, a, b) => a.has_notation() || b.has_notation(),
            Expr::Call(_, args) | Expr::Tuple(args) | Expr::List(args, ..) => args.iter().any(Expr::has_notation),
            Expr::Apply { .. } | Expr::Binder { .. } | Expr::Op { .. } | Expr::Matrix { .. } | Expr::Index { .. } | Expr::Prime { .. } | Expr::Cond(_) | Expr::Text(_) => true,
        }
    }

    /// 節の数（展開した式の大きさの上限を調べるのに使う）
    /// 木の深さ（いちばん深い葉までの段の数。`depth.rs` の守りで、開いた後の式を見る）
    pub fn depth(&self) -> usize {
        let of = |v: &[Expr]| v.iter().map(Expr::depth).max().unwrap_or(0);
        1 + match self {
            Expr::Num(_) | Expr::Const(_) | Expr::Var(_) | Expr::Prime { .. } | Expr::Cond(_) | Expr::Text(_) => 0,
            Expr::Neg(a) => a.depth(),
            Expr::Bin(_, a, b) => a.depth().max(b.depth()),
            Expr::Call(_, args) | Expr::Tuple(args) | Expr::List(args, ..) | Expr::Apply { args, .. } | Expr::Op { args, .. } | Expr::Matrix { items: args, .. } => of(args),
            Expr::Index { index, .. } => index.depth(),
            Expr::Binder { args, body, .. } => of(args).max(body.depth()),
        }
    }

    pub fn node_count(&self) -> usize {
        1 + match self {
            Expr::Num(_) | Expr::Const(_) | Expr::Var(_) | Expr::Prime { .. } | Expr::Cond(_) | Expr::Text(_) => 0,
            Expr::Neg(a) => a.node_count(),
            Expr::Bin(_, a, b) => a.node_count() + b.node_count(),
            Expr::Call(_, args) | Expr::Tuple(args) | Expr::List(args, ..) | Expr::Apply { args, .. } | Expr::Op { args, .. } => {
                args.iter().map(Expr::node_count).sum()
            }
            Expr::Matrix { items, .. } => items.iter().map(Expr::node_count).sum(),
            Expr::Index { index, .. } => index.node_count(),
            Expr::Binder { args, body, .. } => args.iter().map(Expr::node_count).sum::<usize>() + body.node_count(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Constant {
    Pi,
    E,
    I,
    /// オイラーの定数 γ（入力の名前は `eulergamma`。ギリシャ文字 1 字は変数のまま。計画 docs/plan-exact-core.md の D10）
    EulerGamma,
    /// カタランの定数 G（入力の名前は `catalan`）
    Catalan,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Pow,
}

/// 解析エラー（`pos` は文字単位の位置）
#[derive(Debug, Clone, PartialEq)]
pub struct ParseError {
    pub message: String,
    pub pos: usize,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}（{}文字目）", self.message, self.pos + 1)
    }
}

fn err<T>(message: impl Into<String>, pos: usize) -> Result<T, ParseError> {
    Err(ParseError {
        message: message.into(),
        pos,
    })
}

// ---------------------------------------------------------------------------
// 字句解析（文字列 → トークン列）
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Tok {
    Num(f64),
    Var(String),
    Const(Constant),
    Func(Func),
    /// 関数の表に無い双曲線関数の仲間（[`RECIPROCAL_NAMES`]）: `Recip(f, false)` は 1/f(x)（sech = 1/cosh）、`Recip(f, true)` は f(1/x)（arsech = arcosh(1/x)）
    Recip(Func, bool),
    Plus,
    Minus,
    Star,
    /// ⊛（LaTeX の `\ast`。両側が関数なら畳み込み、ほかは積。文書 25 の D6。[`Parser::term`]）
    Ast,
    Slash,
    Caret,
    Bang,
    LParen,
    LBracket,
    RBracket,
    RParen,
    Comma,
    /// 関係（`=`・不等号）。括弧の外でだけ使える（[`parse_system`]）
    Rel(Rel),
    /// `@名前`（新しい演算子）
    Op(String),
    /// `'`（プライム）
    Prime,
    /// `_(`（数字でない添字の始まり。閉じ括弧は ')'）
    Sub,
    /// `;`（行列の行の区切り）
    Semi,
    /// `⟦`・`⟧`（行列の括弧）
    LMat,
    RMat,
    /// `×`（外積・直積。スカラーどうしなら掛け算）
    Cross,
    /// `∘`（関数の合成）
    Compose,
    /// `%%`（a mod b。掛け算と同じ強さ。LaTeX の `\bmod`）
    Mod,
    /// `…`（リストの中の、等差の並びの省略）
    Ellipsis,
    /// 論理・集合の記号（∧ ∨ ¬ ⇒ ⇐ ⇔ ⊕ ⊼ ⊽ ∩ ∪ ∖ △ ∈ ∉ ∋ ≠ ⊤ ⊥ ∅ ℝ ℤ ℕ ℂ ℚ ⦃ ∣ ⦄ ᶜ ∁。計画 M11）
    Sym(char),
    /// `±`・`∓`（両方の符号の図形）
    PlusMinus,
    MinusPlus,
    /// 文字列 `"…"`（L システムの規則。文書 3 の I0）
    Str(String),
    Eof,
}

/// `@名前` の演算子の読み方
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpKind {
    /// `@sum(n, 1, 10) 項`: 括弧の中の最初が束縛する変数、残りが引数。中身は直後の項
    Binder,
    /// `@grad 項`: 括弧を付けずに、直後の項に掛かる
    Prefix,
    /// `@det(A)`: ふつうの関数と同じ形
    Func,
    /// `@ddir(u) 項`: 括弧の中は式 1 つ（変数の名前でなくてよい）、中身は直後の項（方向微分 $D_{\mathbf u}$。文書 2 の W0）
    Directed,
}

/// $\lim_{n\to\infty}\sqrt{n^2+n}-n$ の $-n$ のように、極限の後ろの項に極限の文字が残っていれば、最後のその項まで極限の中に入れる
/// （極限の外では、その文字に意味が無い）。$\lim a_n+\lim b_n$・$\lim a_n+c$ は、別々の項のまま
fn wide_limits(parts: Vec<(BinOp, Expr)>) -> Expr {
    let mut parts: std::collections::VecDeque<(BinOp, Expr)> = parts.into();
    let mut sum: Option<Expr> = None;
    while let Some((op, mut e)) = parts.pop_front() {
        if let Expr::Binder { op: name, var, body, .. } = &mut e {
            if name == "lim" || name == "seqlim" {
                if let Some(last) = parts.iter().rposition(|p| p.1.uses_var(var)) {
                    for (o, x) in parts.drain(..=last) {
                        **body = Expr::Bin(o, Box::new((**body).clone()), Box::new(x));
                    }
                }
            }
        }
        sum = Some(match sum {
            None => e,
            Some(s) => Expr::Bin(op, Box::new(s), Box::new(e)),
        });
    }
    sum.unwrap_or(Expr::Num(0.0))
}

/// 多変数の極限の節の名前（`Expr::Binder { op: MLIM, var: 1 つ目の変数, args: 近づく先の成分, body: 2 つ目以降の変数の [`MLIM_INNER`] の節 }`。
/// 変数ごとに入れ子にした束縛にするので、中身の中だけで変数が外の同じ名前を隠す。文書 2 の X0）
pub const MLIM: &str = "mlim";
/// 多変数の極限の 2 つ目以降の変数を束縛する節（[`MLIM`] の中だけ。`#` で始まるので入力からは書けない）
pub const MLIM_INNER: &str = "#mlim";

/// → の左が式の極限の節（`\lim_{2x\to1}`・`\lim_{(x+y,\,x-y)\to(2,0)}`。文書 2 の X5。D12・D15）:
/// `Expr::Binder { op: PLIM, var: 1 つ目の変数, args: [近づく先の成分…, 向き (0・1・−1)], body: 2 つ目以降の変数の [`MLIM_INNER`] の節 }`。
/// いちばん内側は [`PLIM_PAIR`] の節 `Op { args: [→ の左の成分…, 中身] }`（左も中身も変数の束縛の中に置く）。
/// 束縛するのは → の左の式の文字のうち定義の名前でないもの。パラメータは解析器では分からないので、展開（`Expander::preimage_limit_form`）が外す
pub const PLIM: &str = "#plim";
/// → の左が式の極限のいちばん内側の節（[`PLIM`]）
pub const PLIM_PAIR: &str = "#plim_pair";
/// [`PLIM`] の束縛する変数が残らないときの印（→ の左の文字が全部、定義の引数だった `F(a)=\lim_{2a\to1}…`）。
/// 展開（`Expander::preimage_limit_form`）は数えず、「近づける変数が決まりません」にする
pub const PLIM_NONE: &str = "#plim_none";

/// 行列の直和（ブロック対角）`A ⊕ B` の節 `Op { op: DIRECT_SUM, args: [A, B] }`（文書 21 の RD14・D21。左が行列らしいときだけ。[`matrix_like`]）
pub const DIRECT_SUM: &str = "#dsum";
/// クロネッカー積 `A ⊗ B` の節（行列どうしだけ。数どうしは展開で誤り）
pub const KRONECKER: &str = "#kron";
/// クロネッカー積の累乗 `A^(⊗n)` の節 `Op { args: [A, n] }`
pub const KRONECKER_POWER: &str = "#kronpow";
/// 部分集合を動く和・積の節（`@sumset(J; ∅ ≠ J ⊆ S) 項`。[`Parser::subset_index`]）
pub const SUBSET_SUM: &str = "#sumsub";
pub const SUBSET_PRODUCT: &str = "#prodsub";

/// `⊕` を行列の直和と読む左の式か: 行列の括弧・クロネッカー積と直和の結果・⨁・⨂・行列を定義した名前。
/// 名前の値は定義の表で見る（解析器は値を知らないので、定義の行の右辺が行列の括弧か、展開して行列になるものだけ）
fn matrix_like(e: &Expr) -> bool {
    match e {
        Expr::Matrix { .. } => true,
        Expr::Op { op, .. } => matches!(op.as_str(), DIRECT_SUM | KRONECKER | KRONECKER_POWER),
        Expr::Binder { op, .. } => matches!(op.as_str(), "bigoplus" | "bigotimes"),
        Expr::Var(name) => crate::expand::is_matrix_name(name),
        // 2A ⊕ A^T・(A + B) ⊕ C（文書 37 の LN1）
        Expr::Neg(a) => matrix_like(a),
        Expr::Bin(BinOp::Pow, a, _) => matrix_like(a),
        Expr::Bin(_, a, b) => matrix_like(a) || matrix_like(b),
        _ => false,
    }
}

/// 特殊関数と読めるかもしれない呼び出しの節（文書 21 の RD2・D1・D2）: 添字の付いた大文字 1 字 `T_7(x)`・`J_(nu)(x)`・`Y_3^(2)(phi, theta)`・`C_(n)^(r)` と、
/// 1 文字の名前 `W(x)`・`{eta}(x)`。`Expr::Op { op: SUBCALL, args: [Text(名前), 添字か Text(""), 上付きか Text(""), 引数…] }`。
/// 利用者が名前を定義しているか（パラメータ・定義・数列）は解析器では分からないので、展開（`Expander::sub_call`）が読み分ける:
/// 定義していれば書いたとおり（`T7·x`・数列の項）、していなければ [`SPECIAL_SUBS`] の関数（2.2）
pub const SUBCALL: &str = "#subcall";

/// 特殊関数の書き方（[`SUBCALL`]）: 名前・添字があるか・上付きがあるか・引数の数 → 関数と日本語の名前。
/// 関数の引数は、添字・上付き・括弧の中の順（`Y_l^m(θ, φ)` は sphericalHarmonicY(l, m, θ, φ)。書いた順のまま）
pub const SPECIAL_SUBS: &[(&str, bool, bool, usize, Func, &str)] = &[
    ("J", true, false, 1, Func::BesselJ, "ベッセル関数"),
    ("Y", true, false, 1, Func::BesselY, "第 2 種ベッセル関数"),
    ("I", true, false, 1, Func::BesselI, "変形ベッセル関数"),
    ("K", true, false, 1, Func::BesselK, "第 2 種変形ベッセル関数"),
    ("T", true, false, 1, Func::ChebyshevT, "チェビシェフ多項式"),
    ("U", true, false, 1, Func::ChebyshevU, "第 2 種チェビシェフ多項式"),
    ("H", true, false, 1, Func::HermiteH, "エルミート多項式"),
    // 先頭の係数が 1 のほう（正規分布の重み）。式は [`probabilist_hermite`] が作る
    ("He", true, false, 1, Func::HermiteH, "エルミート多項式（先頭の係数が 1 のほう。正規分布の重み）"),
    ("L", true, false, 1, Func::LaguerreL, "ラゲール多項式"),
    ("P", true, false, 1, Func::LegendreP, "ルジャンドル多項式"),
    ("Y", true, true, 2, Func::SphericalHarmonicY, "球面調和関数"),
    ("C", true, true, 0, Func::NCr, "組合せの数"),
    ("A", true, true, 0, Func::NPr, "順列の数"),
    ("W", false, false, 1, Func::LambertW, "ランベルトの W 関数"),
    ("eta", false, false, 1, Func::Eta, "ディリクレのイータ関数"),
];

/// [`SPECIAL_SUBS`] の行
pub fn special_sub(name: &str, sub: bool, sup: bool, args: usize) -> Option<(Func, &'static str)> {
    SPECIAL_SUBS.iter().find(|s| s.0 == name && s.1 == sub && s.2 == sup && s.3 == args).map(|s| (s.4, s.5))
}

/// $He_n(x)$ の式: 次数が数なら整数の係数の多項式、文字なら $2^{-n/2}H_n(x/\sqrt2)$
pub(crate) fn probabilist_hermite(n: &Expr, x: &Expr) -> Expr {
    let bin = |op, a, b| Expr::Bin(op, Box::new(a), Box::new(b));
    match n {
        Expr::Num(k) if (0.0..=20.0).contains(k) && k.fract() == 0.0 => {
            // 係数 (−1)^j n!/(j! (n−2j)! 2^j)
            let k = *k as u32;
            let mut out: Option<Expr> = None;
            let mut c = 1.0;
            for j in 0..=k / 2 {
                let power = k - 2 * j;
                let term = match power {
                    0 => Expr::Num(c),
                    p => {
                        let v = if p == 1 { x.clone() } else { bin(BinOp::Pow, x.clone(), Expr::Num(f64::from(p))) };
                        if c == 1.0 { v } else { bin(BinOp::Mul, Expr::Num(c), v) }
                    }
                };
                out = Some(match out {
                    None => term,
                    Some(e) => bin(if j % 2 == 1 { BinOp::Sub } else { BinOp::Add }, e, term),
                });
                c = (c * f64::from(power) * (f64::from(power) - 1.0) / f64::from(2 * (j + 1))).round();
            }
            out.unwrap_or(Expr::Num(1.0))
        }
        _ => {
            let two = || Expr::Num(2.0);
            let scale = bin(BinOp::Pow, two(), Expr::Neg(Box::new(bin(BinOp::Div, n.clone(), two()))));
            let at = bin(BinOp::Div, x.clone(), Expr::Call(Func::Sqrt, vec![two()]));
            bin(BinOp::Mul, scale, Expr::Call(Func::HermiteH, vec![n.clone(), at]))
        }
    }
}

/// [`SUBCALL`] の節の中身
pub struct SubCall<'a> {
    pub name: &'a str,
    pub sub: Option<&'a Expr>,
    pub sup: Option<&'a Expr>,
    pub args: &'a [Expr],
}

impl SubCall<'_> {
    /// 節を作る
    pub(crate) fn expr(name: &str, sub: Option<Expr>, sup: Option<Expr>, args: Vec<Expr>) -> Expr {
        let none = || Expr::Text(String::new());
        let mut all = vec![Expr::Text(name.into()), sub.unwrap_or_else(none), sup.unwrap_or_else(none)];
        all.extend(args);
        Expr::Op { op: SUBCALL.into(), args: all }
    }

    /// [`SUBCALL`] の節の引数を読む
    pub fn of(args: &[Expr]) -> Option<SubCall<'_>> {
        let [Expr::Text(name), sub, sup, rest @ ..] = args else { return None };
        let given = |e: &Expr| !matches!(e, Expr::Text(t) if t.is_empty());
        Some(SubCall { name, sub: given(sub).then_some(sub), sup: given(sup).then_some(sup), args: rest })
    }

    /// 書いたとおりの式（名前を利用者が定義しているとき）: `T_7(x)` は T7·x、`J_(n)(x)` は J_(n)·x、`C_(n)^(r)` は (C_(n))^r
    pub fn as_written(&self) -> Expr {
        let mut head = match self.sub {
            None => Expr::Var(self.name.into()),
            // 数字だけの添字は字句が名前に付ける（w_2 は w2）
            Some(Expr::Num(n)) if n.fract() == 0.0 && *n >= 0.0 && *n < 1e15 => Expr::Var(format!("{}{}", self.name, *n as u64)),
            Some(sub) => Expr::Index { name: self.name.into(), index: Box::new(sub.clone()) },
        };
        if let Some(sup) = self.sup {
            head = Expr::Bin(BinOp::Pow, Box::new(head), Box::new(sup.clone()));
        }
        match self.args {
            [] => head,
            [one] => Expr::Bin(BinOp::Mul, Box::new(head), Box::new(one.clone())),
            many => Expr::Bin(BinOp::Mul, Box::new(head), Box::new(Expr::Tuple(many.to_vec()))),
        }
    }
}

/// 多変数の極限の節（[`MLIM`] の `var` と `body`）から、変数の名前の列と中身を取り出す
pub fn unroll_mlim<'a>(var: &str, body: &'a Expr) -> (Vec<String>, &'a Expr) {
    let mut vars = vec![var.to_string()];
    let mut body = body;
    while let Expr::Binder { op, var, body: inner, .. } = body {
        if op != MLIM_INNER {
            break;
        }
        vars.push(var.clone());
        body = inner;
    }
    (vars, body)
}

/// `@名前` の演算子が、変数を本当に束縛するか（Σ・Π・積分は束縛する。微分・差分は、結果がその変数の式なので束縛しない）
pub fn binds(op: &str) -> bool {
    !matches!(op, "diff" | "fdiff" | "bdiff" | "cdiff") && !crate::discrete::keeps_variable(op)
}

/// アダマールの有限部分の積分 `@fpint(t, a, b) 項`（文書 41 の CG3）
pub(crate) const FP_INT: &str = "fpint";

/// `@名前` の演算子の一覧（名前 → 読み方）。ステップごとに足す（計画 `docs/plan-math-notation.md`）
pub fn op_kind(name: &str) -> Option<OpKind> {
    Some(match name {
        // fdiff・bdiff・cdiff: 前進・後退・中心差分（総和の逆）
        // max・min・sup・inf: 添字つきの最大・最小 `@max(t, a, b) 項`（等分点での近似。計画 M12）
        // pvint: コーシーの主値の定積分 `@pvint(t, a, b) 項`（計画 stage2b。区間の中の特異点の両側を、等しい距離でまとめて積分する）
        // laplace・ilaplace: ラプラス変換 `@laplace(t) f`・逆変換 `@ilaplace(s) F`（答えは x の関数として描く。文書 8 の OD1）
        "sum" | "prod" | "int" | "pvint" | "fpint" | "lim" | "seqlim" | "diff" | "fdiff" | "bdiff" | "cdiff" | "max" | "min" | "sup" | "inf" | "laplace" | "ilaplace" | crate::expand::boxes::BOX => OpKind::Binder,
        // 多変数の極限 `@mlim((x, y), (a, b)) 中身`（LaTeX の \lim_{(x,y)\to(a,b)}。文書 2 の X0。[`Parser::op`] で読む）
        "mlim" => OpKind::Binder,
        // 留数 `@res(z, a) f`（\operatorname{Res}_{z=a} f。文書 6 の Z3）
        "res" => OpKind::Binder,
        // べき級数の係数 `@coef(x, n) f`（[x^n] f(x)。文書 44）
        "coef" => OpKind::Binder,
        // 回転数 `@ind(経路; a)`（\operatorname{ind}_\gamma(a)。経路は @intset の範囲と同じ書き方。[`Parser::winding_number`] で読む。文書 6 の Z3）
        "ind" => OpKind::Func,
        // ∃・∀（条件の中で logic_atom が読む。行の先頭の形の一部は equation.rs の quantified が先に受ける。計画 M12・文書 13 の RL3）
        "exists" | "forall" | "unique" => OpKind::Func,
        "cases" | "intset" | "sumset" | "prodset" | "bigcup" | "bigcap" | "bigvee" | "bigwedge" => OpKind::Func,
        // 底のある対数 `@logbase(b) x`（[`Parser::op`] で読む。#164）
        "logbase" | "resultant" => OpKind::Func,
        // q-ポッホハマー記号 `@qpoch(a, q, n)` = Π_{j=0}^{n-1}(1 − a q^j)（latex.ts が (a;q)_n から作る。文書 19 の EL16・D27）
        "qpoch" => OpKind::Func,
        // 数の書き方（文書 21 の RD5・D6）: ガウス記号 @gauss(x) = ⌊x⌋（latex.ts が [x] から）・小数部分 @fracpart(x) = x − ⌊x⌋（\{x\} から）・
        // 帯分数 @mixed(2, 1, 3) = 7/3（2\frac13 から）。どれも読み方の行を出す
        "gauss" | "fracpart" | "mixed" => OpKind::Func,
        // 番号と範囲を付けた族の右辺 `@indexed(i,j;引数;右辺;条件;…)` と、剰余の番号の条件 `@cyclic(i,n)`（`textbook/index_rows.rs` が作る）
        "indexed" | "cyclic" => OpKind::Func,
        // 点での偏微分 `@argat(@diff(x) f,1,5)`（`derivatives/named.rs` が、f の行の引数の名前で開く）
        "argat" => OpKind::Func,
        // 下降階乗 @falling(n, r) = n(n−1)⋯(n−r+1)（latex.ts が (n)_r から作る。文書 21 の RD4・D15）。読み方の行を出す
        "falling" => OpKind::Func,
        // 指示関数の値 @indicator(@cases(1, 条件; 0))（latex.ts が引数のある \mathbf{1}_S(x) から作る。文書 23 の ST1・D8）。中身のまま、読み方の行を出す
        "indicator" | "iverson" => OpKind::Func,
        // 閉包・内部・外部 @cl(A)・@interior(A)・@ext(A)（集合の式の中だけ。文書 11 の BD3）
        "cl" | "interior" | "ext" | "relcl" | "relint" | "relbd" | "relext" | DERIVED => OpKind::Func,
        // 同値類 @class(a, ∼)（latex.ts が [a]_{\sim}・\left[a\right]_{R} から作る。集合の式の中だけ。文書 13 の QT0）
        "class" => OpKind::Func,
        // 順序（文書 13 の PO0）: 上界・下界の集合 @ub(S)・@lb(S)、極大元・極小元 @maximal(S)・@minimal(S)（集合の式の中・1 行にそれだけ）、
        // 上限・下限・最大・最小の値 @supof(S)・@infof(S)・@maxof(S)・@minof(S)（式の中で使える。展開の段で数・点に書き換える）。
        // 2 つ目の引数は順序の関係（`@ub(S, ≼)`。無ければ定義した ≼ か、実数の ≤・平面の成分ごとの ≤）
        "ub" | "lb" | "maximal" | "minimal" | "supof" | "infof" | "maxof" | "minof" => OpKind::Func,
        // ベクトルと行列（計画 M6・M7）
        "det" | "tr" | "inv" | "transpose" | "norm" | "dot" | "cross" | "angle" | "ker" | "im" | "dim" | "rank" | "eig" => OpKind::Func,
        // 張る空間 @span(v₁, …, v_k)（latex.ts が \operatorname{span}\{…\} から作る。列が v_i の行列の像と同じ。文書 23 の ST4・D11）
        "span" => OpKind::Func,
        // 図形の関数（L1。expand/geometry.rs）
        "mid" | "divide" | "centroid" | "dist" | "foot" | "reflect" | "rotate" | "meet" | "circumcenter" | "incenter" | "orthocenter" => OpKind::Func,
        // 対角化・ジョルダン標準形・グラム・シュミット（1 行にそれだけ。文書 8 の LA1）
        "diagonalize" | "jordan" | "gramschmidt" => OpKind::Func,
        // テイラー多項式 @taylor(f, x, a, n)
        "taylor" => OpKind::Func,
        // 多重指数の和 @multisum(α, 0, N)（derivatives/repeated.rs が、読む前に @taylor へ直す）
        "multisum" => OpKind::Func,
        // フーリエ級数の部分和 @fourier(f, N)・@fourier(f, N, P)（文書 4 の E0）
        "fourier" => OpKind::Func,
        // 周転円 @epicycles(γ, N, τ)（1 行にそれだけ。文書 4 の E1）
        "epicycles" => OpKind::Func,
        // 軌跡 @locus(M, t)・@locus(M, t, a, b)（1 行にそれだけ。文書 6 の L2）
        "locus" => OpKind::Func,
        // 包絡線 @envelope(F, a)・@envelope(F, a, 0 ≤ a ≤ 1)（1 行にそれだけ。文書 6 の L6）
        "envelope" => OpKind::Func,
        // 形を指定する命令 @factor(式)・@expand・@apart（文書 8 の SC2。今の道では中身そのもの）
        "factor" | "expand" | "apart" => OpKind::Func,
        // 論理回路の記法（文書 9 の BL1）: 行を包む @boolean(…) と、最小項・最大項・ドントケアの番号 @minterms(1, 3)・@maxterms・@dontcare
        "boolean" | "minterms" | "maxterms" | "dontcare" => OpKind::Func,
        // 順序回路の状態遷移表 @fsm ⟦…⟧（文書 9 の SQ0。中身は exact::sequential が文字のまま読む）
        "fsm" => OpKind::Func,
        // 停留点 @crit f（1 行にそれだけ。equation.rs が行ごと読む）
        "crit" | "cobweb" | "orbit" | "orbitpoints" | "recurrence" | "bifurcation" => OpKind::Func,
        // 脱出時間 @escape(z_0, N)（1 行にそれだけ。文書 3 の F0）
        "escape" => OpKind::Func,
        // ニュートン法の図 @newton(f, N)（1 行にそれだけ。文書 3 の F3）
        "newton" => OpKind::Func,
        // 反復の写像で点の群を動かす @iterate(g, N)（1 行にそれだけ。文書 3 の F5）
        "iterate" => OpKind::Func,
        // 収束で塗る一般の反復 @converge(z_0, N)（1 行にそれだけ。文書 3 の F6）
        "converge" => OpKind::Func,
        // L システム @lsystem("F", "F=F+F--F+F", 60°, n)（1 行にそれだけ。文書 3 の I0）
        "lsystem" => OpKind::Func,
        // IFS @ifs(f, g, h)・@ifs(f, g, h, n)（写像の並びの点群。1 行にそれだけ。文書 3 の I1）
        "ifs" => OpKind::Func,
        // アポロニウスのガスケット @apollonius(n)・@apollonius(k₁, k₂, k₃, n)（1 行にそれだけ。文書 3 の Y2）
        "apollonius" => OpKind::Func,
        // 3D のフラクタル @menger(n)・@mandelbulb(p, N)（1 行にそれだけ。文書 3 の I3）
        "menger" | "mandelbulb" => OpKind::Func,
        // 双曲幾何（文書 3 の Y0）: 描く行 @hline(p, q)・@hseg(p, q)・@hpolygon(p₁, …)・@hcircle(c, r)（1 行にそれだけ）と、
        // 値 @hdist(p, q)・@hangle(a, b, c)（式の中で使える。展開の段で式に書き換える）
        "hline" | "hseg" | "hpolygon" | "hcircle" | "hdist" | "hangle" => OpKind::Func,
        // 敷き詰め @tiling(p, q)・@tiling(p, q, a)（1 行にそれだけ。文書 3 の Y1）
        "tiling" => OpKind::Func,
        // 辺の貼り合わせ @surface(97, 98, -97, -98)（1 行にそれだけ。文字コード、逆向きは負。文書 1 の U1）
        "surface" => OpKind::Func,
        // 管 @tube(γ, r)・絡み数 @lk(γ₁, γ₂)（1 行にそれだけ。文書 1 の U3）
        "tube" | "lk" => OpKind::Func,
        // 極小曲面 @weierstrass(f, g)（1 行にそれだけ。文書 4 の J0）
        "weierstrass" => OpKind::Func,
        // 等角写像の行 @conformal(f)（z ↦ f(z) から。1 行にそれだけ。文書 4 の C0）
        "conformal" => OpKind::Func,
        // 線形写像の行 @linear(A)（\vec{x} ↦ A\vec{x} から。1 行にそれだけ。文書 14 の LX1）
        "linear" => OpKind::Func,
        // 点での値 @at(式, x, a, y, b, …)
        "at" | "evaldiff" => OpKind::Func,
        // ベクトル場の演算子: 勾配・発散・回転・ラプラシアン（直後の項に掛かる）
        "grad" | "div" | "rot" | "curl" | "lap" => OpKind::Prefix,
        // 方向微分 `@ddir(u) f`（LaTeX の D_{\mathbf u} f。文書 2 の W0）
        "ddir" | "dirv" => OpKind::Directed,
        // 引数の番号の偏微分 `@pdiff(k) f`（LaTeX の D_1 f。k 番目の引数で微分する。文書 21 の RD4）
        "pdiff" => OpKind::Directed,
        // 文書 21 の RD14（D19〜D23）: ダランベール演算子 `@dalembert u`（\Box u。直後の項に掛かる）
        "dalembert" => OpKind::Prefix,
        // 上極限・下極限 `@limsup(n, ∞) a_n`（\lim と同じ引数）、添字で重ねた直和・クロネッカー積 `@bigoplus(i, 1, k) A_i`
        // 集合の列の極限 `@limset(n, ∞) A_n`（`@lim` から set_limit.rs が書き直す）
        "limsup" | "liminf" | "limset" | "bigoplus" | "bigotimes" => OpKind::Binder,
        // 多項式の全次数 `@deg(p)`・`@deg p`（括弧が無ければ直後の 1 つ）
        "deg" => OpKind::Func,
        // 外冪 ⋀^k（\bigwedge^k。抽象のベクトル空間の記号で、展開で「計算できません」の誤り）
        "wedgepow" => OpKind::Func,
        // 極限で確かめる主張（1 行にそれだけ。claim::limits が読む）: 漸近等価 `@asymp(x, a, f, g)`・
        // 一様収束 `@unif(f_n, f)`・`@unif(f_n, f, x, a, b)`・収束 `@tends(a_n, a)`・`@tends(f_n, f, x, a, b)`
        "asymp" | "unif" | "tends" => OpKind::Func,
        // 条件で決めた写像の値（文書 36 の RG5）
        _ if name == crate::relation::implicit::TEXT => OpKind::Binder,
        _ if name == crate::implicit_maps::whole::NAME => OpKind::Func,
        // 分割・測度の、変数を束縛する命令と、直後の項に掛かる命令（文書 28。表は views::BINDERS・PREFIXES）
        // 値としての ∧・∨・⊕・¬・⇒（文書 32 の BA1）
        _ if crate::value_logic::function(name).is_some() || name == crate::permutation::NAME || name == crate::textbook::entries::NAME || name == crate::textbook::fills::NAME || name == crate::textbook::hulls::NAME => OpKind::Func,
        _ if crate::views::BINDERS.contains(&name) => OpKind::Binder,
        _ if crate::views::PREFIXES.contains(&name) => OpKind::Prefix,
        // 分野ごとの見方の命令 @fit(P, ax+b)・@table(c, m, n)・@prob(…) など（文書 25。名前の表は views。ここには足さない）
        // 差分の階数・下降階乗など、解析器の中だけの命令（文書 41 の CG4）
        _ if crate::discrete::is_written(name) => OpKind::Func,
        _ if crate::views::has(name) => OpKind::Func,
        _ => return None,
    })
}

/// 関係演算子
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rel {
    Eq,
    Lt,
    Le,
    Gt,
    Ge,
}

/// 範囲を共有する略記を、変数ごとの行に分ける。カンマで区切った行のうち、関係の無い「変数 1 つだけ」の行
/// （今までは「行ごとに = か不等号を付けてください」のエラー）を、前の行の最後の変数・次の行の最初の変数と組にする:
///
/// - `−1 ≤ x, y, z ≤ 1` → `−1 ≤ x ≤ 1`, `−1 ≤ y ≤ 1`, `−1 ≤ z ≤ 1`
/// - `0 ≤ x, y, z` → `0 ≤ x`, `0 ≤ y`, `0 ≤ z`、`x, y ≥ 0` → `x ≥ 0`, `y ≥ 0`
///
/// 変数だけの行が無い `0 ≤ x, y ≤ 1` は、今までどおり 2 つの条件（x ≥ 0 と y ≤ 1）。
/// 集合の条件 `{(x, y, z) | −1 ≤ x, y, z ≤ 1}` でも同じ（[`Parser::formula`]）
pub fn expand_shared_bounds(chains: Vec<Chain>) -> Vec<Chain> {
    expand_shared_bounds_with(chains, false)
}

/// 行の [`expand_shared_bounds`]（2026-12-09 の AB4）。名前だけでなく、文字を含む式の並び `|x|, |y| ≤ 1` も式ごとの範囲にする
/// （集合の条件・積分の範囲 [`shared_bounds_in_formulas`] と同じ読み）。ただし組 `(cos t, sin t)` は媒介変数表示の形の行なので、並びに入れない。
/// 並びが組にならない行（`|x|, |y|` だけ）は、今までどおり後で「行ごとに = か不等号を…」の誤り
pub fn expand_shared_bounds_in_row(chains: Vec<Chain>) -> Vec<Chain> {
    if chains.iter().any(|c| c.rels.is_empty() && matches!(c.exprs.as_slice(), [Expr::Tuple(_)])) {
        return expand_shared_bounds_with(chains, false);
    }
    expand_shared_bounds_with(chains, true)
}

/// [`expand_shared_bounds`]。`exprs` が true なら、変数の名前でない式（`|x|, |y| ≤ 1` の `|x|`。文字を含むもの）も並べられる。
/// そのときだけ、組にする隣の端も、文字を含む式でよい（並びが名前だけなら、隣の端は今までどおり名前だけ）
fn expand_shared_bounds_with(chains: Vec<Chain>, exprs: bool) -> Vec<Chain> {
    let has_vars = |e: &Expr| {
        let mut v = Vec::new();
        e.collect_vars(&mut v);
        !v.is_empty()
    };
    let bare = |c: &Chain| {
        c.rels.is_empty()
            && match c.exprs.as_slice() {
                [Expr::Var(_)] => true,
                [e] => exprs && has_vars(e),
                _ => false,
            }
    };
    if !chains.iter().any(bare) {
        return chains;
    }
    let mut out: Vec<Chain> = Vec::new();
    let mut i = 0;
    while i < chains.len() {
        if !bare(&chains[i]) {
            out.push(chains[i].clone());
            i += 1;
            continue;
        }
        // 変数だけの行の並び [i, j)
        let mut j = i;
        while j < chains.len() && bare(&chains[j]) {
            j += 1;
        }
        let loose = chains[i..j].iter().any(|c| !matches!(c.exprs[0], Expr::Var(_)));
        let end_ok = |e: Option<&Expr>| match e {
            Some(Expr::Var(_)) => true,
            Some(e) => loose && has_vars(e),
            None => false,
        };
        let mut vars: Vec<(Expr, usize)> = chains[i..j].iter().map(|c| (c.exprs[0].clone(), c.pos[0])).collect();
        // 前の行（関係があり、最後が変数）を、範囲の左側として使う
        let left = out.last().filter(|c| !c.rels.is_empty() && end_ok(c.exprs.last())).cloned();
        if let Some(l) = &left {
            out.pop();
            vars.insert(0, (l.exprs.last().cloned().unwrap_or(Expr::Num(0.0)), *l.pos.last().unwrap_or(&0)));
        }
        // 次の行（関係があり、最初が変数）を、範囲の右側として使う
        let right = chains.get(j).filter(|c| !c.rels.is_empty() && end_ok(c.exprs.first())).cloned();
        if let Some(r) = &right {
            vars.push((r.exprs[0].clone(), r.pos[0]));
            j += 1;
        }
        if left.is_none() && right.is_none() {
            // 範囲が無い: そのまま（後でエラーになる）
            out.extend(chains[i..j].iter().cloned());
            i = j;
            continue;
        }
        for (v, at) in vars {
            let mut c = Chain { exprs: Vec::new(), rels: Vec::new(), pos: Vec::new() };
            if let Some(l) = &left {
                let n = l.exprs.len() - 1;
                c.exprs.extend(l.exprs[..n].iter().cloned());
                c.pos.extend(l.pos[..n].iter().copied());
                c.rels.extend(l.rels.iter().copied());
            }
            c.exprs.push(v);
            c.pos.push(at);
            if let Some(r) = &right {
                c.exprs.extend(r.exprs[1..].iter().cloned());
                c.pos.extend(r.pos[1..].iter().copied());
                c.rels.extend(r.rels.iter().copied());
            }
            out.push(c);
        }
        i = j;
    }
    out
}

/// 条件の並び（`,` で区切ったもの）の 1 つ（[`shared_bounds_in_formulas`] に渡す）
enum CondPart {
    F(Formula),
    /// 関係の無い式だけ（名前 `x`・`|x|`・`±1`）。略の一部にならなければ、名前は集合の名前（点がその集合に入る）、
    /// ほかは `err`（読んだときの誤り）
    Bare { e: Expr, pos: usize, err: Option<ParseError> },
}

/// `f` が「式 ∈ 集合」「式 ∉ 集合」「式 ≠ 値」なら、左の式を `listed` のそれぞれにした条件
/// （`x, y ∈ S` の `x`。名前が重なれば略にしない: `t, t ∈ ℝ`）
fn distribute(f: &Formula, listed: &[Expr]) -> Option<Vec<Formula>> {
    let head = match f {
        Formula::In(h, _) | Formula::Ne(h, _) => h,
        Formula::Not(g) => match &**g {
            Formula::In(h, _) => h,
            _ => return None,
        },
        _ => return None,
    };
    if listed.is_empty() || matches!(head, Expr::Tuple(_)) || listed.iter().any(|e| matches!(e, Expr::Tuple(_))) {
        return None;
    }
    for (k, e) in listed.iter().enumerate() {
        if e == head || listed[..k].contains(e) {
            return None;
        }
    }
    Some(
        listed
            .iter()
            .map(|e| match f {
                Formula::In(_, s) => Formula::In(e.clone(), s.clone()),
                Formula::Ne(_, r) => Formula::Ne(e.clone(), r.clone()),
                Formula::Not(g) => match &**g {
                    Formula::In(_, s) => Formula::Not(Box::new(Formula::In(e.clone(), s.clone()))),
                    g => g.clone(),
                },
                g => g.clone(),
            })
            .collect(),
    )
}

/// 条件の並び（`,` で区切ったもの）の中の、まとめて書いた略記を、式ごとの条件に分ける:
///
/// - `x, y ∈ S`・`x, y ∉ S`・`x, y ≠ 0` → 名前ごとの ∈・∉・≠（`c₁, c₂ ∈ ℝ`・`s, t ∈ [0, 1]`）
/// - `x ≠ 0, ±1`・`x ≠ 0, 1, 2` → `x ≠ 0, x ≠ ±1`（≠ の後ろに、文字を含まない値だけを並べたもの）
/// - `−1 ≤ x, y, z ≤ 1`・`|x|, |y| ≤ 1` → 式ごとの範囲（[`expand_shared_bounds`]）
///
/// 関係の無い式だけの条件は、名前なら集合の名前（`Formula::Set(SetE::Named)`）として読まれているので、
/// 隣に ∈・≠・範囲があるときだけ略にする。行・集合の条件・Σ の条件・`@intset` の範囲が全部ここを通る
fn shared_bounds_in_formulas(parts: Vec<CondPart>) -> Result<Vec<Formula>, ParseError> {
    let no_vars = |e: &Expr| {
        let mut v = Vec::new();
        e.collect_vars(&mut v);
        v.is_empty()
    };
    // 1. ∈・∉・≠ の前に並べた式と、≠ の後ろに並べた値
    let mut mid: Vec<CondPart> = Vec::new();
    let mut run: Vec<CondPart> = Vec::new();
    // 直前の ≠ の左辺（後ろに並べた値を、それぞれの ≠ にする）
    let mut ne_left: Vec<Expr> = Vec::new();
    for p in parts {
        match p {
            CondPart::Bare { e, pos, err } => {
                if run.is_empty() && !ne_left.is_empty() && no_vars(&e) {
                    mid.extend(ne_left.iter().map(|l| CondPart::F(Formula::Ne(l.clone(), e.clone()))));
                    continue;
                }
                ne_left.clear();
                run.push(CondPart::Bare { e, pos, err });
            }
            CondPart::F(f) => {
                let listed: Vec<Expr> = run
                    .iter()
                    .filter_map(|b| match b {
                        CondPart::Bare { e, .. } => Some(e.clone()),
                        CondPart::F(_) => None,
                    })
                    .collect();
                ne_left.clear();
                match distribute(&f, &listed) {
                    Some(fs) => {
                        run.clear();
                        mid.extend(fs.into_iter().map(CondPart::F));
                        if matches!(f, Formula::Ne(..)) {
                            ne_left = listed;
                        }
                    }
                    None => mid.append(&mut run),
                }
                if let Formula::Ne(l, _) = &f {
                    ne_left.push(l.clone());
                }
                mid.push(CondPart::F(f));
            }
        }
    }
    mid.append(&mut run);
    // 2. 範囲を共有する略記（関係の連鎖と、式だけの条件の並び）
    let mut errs: Vec<(usize, ParseError)> = Vec::new();
    let mut out = Vec::new();
    let mut chains: Vec<Chain> = Vec::new();
    let flush = |chains: &mut Vec<Chain>, out: &mut Vec<Formula>, errs: &mut Vec<(usize, ParseError)>| -> Result<(), ParseError> {
        for c in expand_shared_bounds_with(std::mem::take(chains), true) {
            if !c.rels.is_empty() {
                out.push(Formula::Chain(c));
                continue;
            }
            match c.exprs.as_slice() {
                [Expr::Var(n)] => out.push(Formula::Set(SetE::Named(n.clone()))),
                [e] => {
                    let at = c.pos[0];
                    if let Some(k) = errs.iter().position(|(p, _)| *p == at) {
                        return Err(errs.swap_remove(k).1);
                    }
                    out.push(Formula::Set(set_of_expr(e.clone(), at)?));
                }
                _ => out.push(Formula::Chain(c)),
            }
        }
        Ok(())
    };
    for p in mid {
        match p {
            CondPart::F(Formula::Chain(c)) => chains.push(c),
            CondPart::Bare { e, pos, err } => {
                if let Some(err) = err {
                    errs.push((pos, err));
                }
                chains.push(Chain { exprs: vec![e], rels: Vec::new(), pos: vec![pos] });
            }
            CondPart::F(other) => {
                flush(&mut chains, &mut out, &mut errs)?;
                out.push(other);
            }
        }
    }
    flush(&mut chains, &mut out, &mut errs)?;
    Ok(out)
}

/// `@intset` の範囲の関係の連鎖 `Expr::Op { op: "rel:≤<", … }`（[`Parser::relation_chain`]）を [`Chain`] にする
pub(crate) fn chain_of_rel(e: Expr) -> Chain {
    let Expr::Op { op, args } = e else { return Chain { pos: vec![0], exprs: vec![e], rels: Vec::new() } };
    let rels = op
        .trim_start_matches("rel:")
        .chars()
        .map(|c| match c {
            '=' => Rel::Eq,
            '<' => Rel::Lt,
            '≤' => Rel::Le,
            '>' => Rel::Gt,
            _ => Rel::Ge,
        })
        .collect();
    Chain { pos: vec![0; args.len()], exprs: args, rels }
}

/// [`chain_of_rel`] の逆
pub(crate) fn rel_of_chain(c: Chain) -> Expr {
    let rels: String = c
        .rels
        .iter()
        .map(|r| match r {
            Rel::Eq => '=',
            Rel::Lt => '<',
            Rel::Le => '≤',
            Rel::Gt => '>',
            Rel::Ge => '≥',
        })
        .collect();
    Expr::Op { op: format!("rel:{rels}"), args: c.exprs }
}

/// 番号の条件が $a\le v\le b$（$a\le v,\ v\le b$・$b\ge v\ge a$ も）だけなら、その端
fn closed_range(cond: &Formula, v: &str) -> Option<[Expr; 2]> {
    fn chains<'a>(f: &'a Formula, out: &mut Vec<&'a Chain>) -> bool {
        match f {
            Formula::Chain(c) => {
                out.push(c);
                true
            }
            Formula::And(all) => all.iter().all(|g| chains(g, out)),
            _ => false,
        }
    }
    let mut all = Vec::new();
    if !chains(cond, &mut all) {
        return None;
    }
    let is_v = |e: &Expr| matches!(e, Expr::Var(n) if n == v);
    let (mut lo, mut hi) = (None, None);
    for c in all {
        for (pair, rel) in c.exprs.windows(2).zip(&c.rels) {
            let (small, large) = match rel {
                Rel::Le => (&pair[0], &pair[1]),
                Rel::Ge => (&pair[1], &pair[0]),
                _ => return None,
            };
            let (slot, end) = if is_v(large) { (&mut lo, small) } else if is_v(small) { (&mut hi, large) } else { return None };
            if end.uses_var(v) || slot.replace(end.clone()).is_some() {
                return None;
            }
        }
    }
    Some([lo?, hi?])
}

/// `index` を変数にした $\Delta f(n)$（画面は `@lap` で送る）を、差分 f(n+1) − f(n) に。x, y, z のある式はラプラシアンのまま。
/// 読み分けと差分の式は [`crate::discrete::delta`]
fn difference_of_index(e: &Expr, index: &str) -> Option<Expr> {
    match e {
        Expr::Op { op, args } if op == "lap" => match args.as_slice() {
            [f] => crate::discrete::delta::over_index(&f.rewrite(&|e| difference_of_index(e, index)), index),
            _ => None,
        },
        // Δf(n) は、先に「微分してから n を入れた値」@at(@lap f(x), x, n) になっている
        Expr::Op { op, args } if op == "at" => {
            let [Expr::Op { op, args: f }, point @ ..] = args.as_slice() else { return None };
            let ("lap", [f]) = (op.as_str(), f.as_slice()) else { return None };
            let value = |n: &str| point.chunks(2).find(|p| p[0] == Expr::Var(n.into())).and_then(|p| p.get(1).cloned());
            let f = f.substitute(&value);
            difference_of_index(&Expr::Op { op: "lap".into(), args: vec![f] }, index)
        }
        _ => None,
    }
}

/// 虚数単位 i を、添字の名前 i にする（添字に i がある Σ・⋃ の条件と中身。[`Parser::index_set`]）
pub(crate) fn imaginary_to_index(e: &Expr) -> Option<Expr> {
    match e {
        Expr::Const(Constant::I) => Some(Expr::Var("i".into())),
        // 中の Σ・Π の条件（Σ_i Π_{j ≠ i} の j ≠ i）の i も、外の添字
        Expr::Cond(f) => Some(Expr::Cond(Box::new(f.rewrite_exprs(&imaginary_to_index)))),
        _ => None,
    }
}

/// 添字 `vars` が名前 1 つで、条件の連鎖の内側にあれば、その連鎖の内側の名前を全部添字にする
/// （`@sumset(i; 1 ≤ i < j ≤ n)` の添字は (i, j)。両端はパラメータ。2026-12-08 の Q4）。内側に名前でない式があれば今のまま
fn chain_inner_indices(vars: Expr, cond: &Formula) -> Expr {
    let is_name = |e: &Expr| matches!(e, Expr::Var(_) | Expr::Const(Constant::I));
    if !is_name(&vars) {
        return vars;
    }
    let parts: Vec<&Formula> = match cond {
        Formula::And(v) => v.iter().collect(),
        f => vec![f],
    };
    for f in parts {
        let Formula::Chain(c) = f else { continue };
        if c.exprs.len() < 4 {
            continue;
        }
        let inner = &c.exprs[1..c.exprs.len() - 1];
        if !inner.contains(&vars) || !inner.iter().all(is_name) {
            continue;
        }
        let mut names: Vec<Expr> = Vec::new();
        for e in inner {
            if !names.contains(e) {
                names.push(e.clone());
            }
        }
        if names.len() > 1 {
            return Expr::Tuple(names);
        }
    }
    vars
}

/// 関係の連鎖 `a ∘₁ b ∘₂ c …`（`exprs` は `rels` より 1 つ多い。関係が無ければ式 1 つ）
#[derive(Debug, Clone, PartialEq)]
pub struct Chain {
    pub exprs: Vec<Expr>,
    pub rels: Vec<Rel>,
    /// 式ごとの、始まりの位置（文字単位）
    pub pos: Vec<usize>,
}

#[derive(Debug, Clone)]
pub(crate) struct Token {
    pub(crate) tok: Tok,
    pub(crate) pos: usize,
}

/// 関数の表（`functions.rs`）に無く、読むときに表の関数へ書き換える名前（文書 21 の RD1。D4 で文字で打っても読む）:
/// (名前, 関数, 引数を逆数にするか)。sech x = 1/cosh x・csch x = 1/sinh x・coth x = 1/tanh x、
/// arsech x = arcosh(1/x)・arcsch x = arsinh(1/x)・arcoth x = artanh(1/x)（実数の定義域では同じ値。`y=\operatorname{sech}(x)` と `y=1/\cosh(x)` は同じ構文木）
const RECIPROCAL_NAMES: &[(&[&str], Func, bool)] = &[
    (&["sech"], Func::Cosh, false),
    (&["csch"], Func::Sinh, false),
    (&["coth"], Func::Tanh, false),
    (&["arsech", "arcsech", "asech"], Func::Acosh, true),
    (&["arcsch", "arccsch", "acsch"], Func::Asinh, true),
    (&["arcoth", "arccoth", "acoth"], Func::Atanh, true),
    // 主値の対数 Log z = ln(z + 0i)。引数が実数でも複素数として読む（`textbook/principal.rs`）
    (&["Log"], Func::Ln, true),
];

/// 識別子として認識する名前（関数と定数）。長いものを優先して照合する。
fn named_tokens() -> Vec<(&'static str, Tok)> {
    let mut v: Vec<(&'static str, Tok)> = Func::all()
        .flat_map(|f| f.names().iter().map(move |n| (*n, Tok::Func(f))))
        .collect();
    for (names, f, inner) in RECIPROCAL_NAMES {
        v.extend(names.iter().map(|n| (*n, Tok::Recip(*f, *inner))));
    }
    v.push(("pi", Tok::Const(Constant::Pi)));
    v.push(("π", Tok::Const(Constant::Pi)));
    v.push(("eulergamma", Tok::Const(Constant::EulerGamma)));
    v.push(("catalan", Tok::Const(Constant::Catalan)));
    v.push(("e", Tok::Const(Constant::E)));
    v.push(("i", Tok::Const(Constant::I)));
    // 座標の名前に使うギリシャ文字（計画 9 章の S38）: 1 つの変数として読む（"theta" を t·h·e·t·a にしない）
    for (names, var) in [
        (&["theta", "θ", "ϑ"][..], "theta"),
        (&["phi", "φ", "ϕ"][..], "phi"),
        (&["rho", "ρ"][..], "rho"),
        (&["sigma", "σ"][..], "sigma"),
        (&["tau", "τ"][..], "tau"),
        (&["mu", "μ"][..], "mu"),
        (&["nu", "ν"][..], "nu"),
    ] {
        for n in names {
            v.push((n, Tok::Var(var.into())));
        }
    }
    // 長い名前から順に試す（"sinh" を "sin" + "h" と誤認しないため）
    v.sort_by_key(|t| std::cmp::Reverse(t.0.chars().count()));
    v
}

/// [`named_tokens`] を、読むときに使う形にした表（最初の 1 回だけ作る）。
/// 前は [`tokenize`] のたびに作り直して並べ替えていた（数百の名前。画面の条件・スライダーの範囲の式を毎コマ計算すると、読む時間の約 8 割）
struct NameTable {
    /// 名前の最初の文字 → その文字で始まる名前（文字の並び）と字句。長い名前から順（同じ長さは [`named_tokens`] の順）
    by_first: std::collections::HashMap<char, Vec<(Vec<char>, Tok)>>,
    /// 数字を含む名前（hyp2F1 など。英字の並びの外まで見て探す）。順は [`named_tokens`] と同じ
    with_digits: Vec<(Vec<char>, Tok)>,
}

fn name_table() -> &'static NameTable {
    static TABLE: std::sync::OnceLock<NameTable> = std::sync::OnceLock::new();
    TABLE.get_or_init(|| {
        let mut by_first: std::collections::HashMap<char, Vec<(Vec<char>, Tok)>> = std::collections::HashMap::new();
        let mut with_digits = Vec::new();
        for (name, tok) in named_tokens() {
            let cs: Vec<char> = name.chars().collect();
            if cs.iter().any(|d| d.is_ascii_digit()) {
                with_digits.push((cs.clone(), tok.clone()));
            }
            if let Some(&c) = cs.first() {
                by_first.entry(c).or_default().push((cs, tok));
            }
        }
        NameTable { by_first, with_digits }
    })
}

/// 「〜が収束」「〜が発散」の字句（文書 33 の TS4。`views/disc/condition.rs` が条件に直す）
const CONVERGENT: char = '⤓';
const DIVERGENT: char = '⤒';

/// [`CONVERGENT`]・[`DIVERGENT`] の字句か
pub(crate) fn is_convergence(t: &Tok) -> bool {
    matches!(t, Tok::Sym(CONVERGENT | DIVERGENT))
}

/// 文だけで決まる字句（[`tokenize`] の、定義の表・束縛している名前で変わる前のもの）
pub(crate) fn written_tokens(src: &str) -> Result<Vec<Token>, ParseError> {
    lexed::known(src).map_or_else(|| lexed::read(src), |k| k.0)
}

pub(crate) fn tokenize(src: &str) -> Result<Vec<Token>, ParseError> {
    crate::depth::check(src).or_else(|e| err(e, 0))?;
    let mut out = match lexed::known(src) {
        Some((known, true)) => known?,
        // 集合の集合の個数 |𝒫(A)| は、命令 1 つに（文書 26 の SN21）
        known => match crate::views::set_of_sets::counted(src) {
            Some(text) => return tokenize(&text),
            None => known.map_or_else(|| lexed::read(src), |k| k.0)?,
        },
    };
    crate::bound::letters(&mut out);
    Ok(out)
}

/// 文の字の並びと、終わりの印を除いた字句（[`crate::generic::Scan`] の中身）。読めない文・字句の位置が文と合わない読み替え（集合の集合の個数）は None。
/// 定義の表・束縛している名前で変わらない文なら、前の答えをそのまま使い回す
pub(crate) fn spread(text: &str) -> Option<lexed::Spread> {
    if let Some(known) = lexed::spread(text) {
        return Some(known);
    }
    let mut toks = tokenize(text).ok()?;
    if matches!(toks.last(), Some(Token { tok: Tok::Eof, .. })) {
        toks.pop();
    }
    let chars: Vec<char> = text.chars().collect();
    if !toks.iter().all(|t| t.pos < chars.len()) {
        return None;
    }
    let out = (std::rc::Rc::new(chars), std::rc::Rc::new(toks));
    // 束縛した名前になりうる i・e（[`crate::bound::letters`]）の無い文だけ
    if !out.1.iter().any(|t| matches!(t.tok, Tok::Const(Constant::I | Constant::E))) {
        lexed::keep_spread(text, &out);
    }
    Some(out)
}

/// [`tokenize`] の、文だけで決まるところ（定義の表・スライダー・束縛している名前によらない。[`lexed`] が覚える）
fn read_tokens(src: &str) -> Result<Vec<Token>, ParseError> {
    let chars: Vec<char> = src.chars().collect();
    let names = name_table();
    let mut out = Vec::new();
    let mut i = 0;

    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        let start = i;

        // 数値
        if c.is_ascii_digit() || (c == '.' && chars.get(i + 1).is_some_and(|d| d.is_ascii_digit())) {
            // 小数点は、点 3 つの … の始まりでないものだけ（0.333... は 0.333 と …）
            while i < chars.len() && (chars[i].is_ascii_digit() || (chars[i] == '.' && chars.get(i + 1) != Some(&'.'))) {
                i += 1;
            }
            let s: String = chars[start..i].iter().collect();
            let n: f64 = match s.parse() {
                Ok(n) => n,
                Err(_) => return err(format!("数値 \"{s}\" を読めません"), start),
            };
            out.push(Token { tok: Tok::Num(n), pos: start });
            continue;
        }

        // 英字の並び: 関数名・定数を最長一致で取り出し、残りは1文字ずつ変数にする
        // 例) "xsinx" → x, sin, x
        // ℝ ℤ ℕ ℂ ℚ ᶜ は文字に分類されるが、名前ではなく集合の記号
        let letter = |c: char| c.is_alphabetic() && !"ℝℤℕℂℚᶜᵀ".contains(c);
        if letter(c) {
            while i < chars.len() && letter(chars[i]) {
                // 条件「Σ … が収束」「… converges」（文書 33 の TS4）
                if let Some((n, apart)) = crate::views::disc::condition::word(&chars[i..]).filter(|_| i == start || !chars[i].is_ascii()) {
                    out.push(Token { tok: Tok::Sym(if apart { DIVERGENT } else { CONVERGENT }), pos: i });
                    i += n;
                    continue;
                }
                // 数字を含む名前（hyp2F1 など）は英字の並びの外まで見て探す
                if let Some((name, tok)) = names.with_digits.iter().find(|(n, _)| chars[i..].starts_with(n)) {
                    out.push(Token { tok: tok.clone(), pos: i });
                    i += name.len();
                    continue;
                }
                let mut end = i;
                while end < chars.len() && letter(chars[end]) {
                    end += 1;
                }
                let rest = &chars[i..end];
                if let Some((name, tok)) = names.by_first.get(&chars[i]).and_then(|l| l.iter().find(|(n, _)| rest.starts_with(n))) {
                    out.push(Token { tok: tok.clone(), pos: i });
                    i += name.len();
                } else {
                    out.push(Token { tok: Tok::Var(chars[i].to_string()), pos: i });
                    i += 1;
                }
            }
            // ψ_(ij)・ψ_12 の ψ は、ディガンマ関数でなく文字の名前
            if chars.get(i) == Some(&'_') {
                if let Some(t) = out.last_mut().filter(|t| t.tok == Tok::Func(Func::Digamma) && matches!(chars.get(t.pos), Some('p' | 'ψ'))) {
                    t.tok = Tok::Var(PSI.into());
                }
            }
            // 数字でない添字: "a_(n+1)"（直前が変数のときだけ）
            if chars.get(i) == Some(&'_') && chars.get(i + 1) == Some(&'(') && matches!(out.last(), Some(Token { tok: Tok::Var(_), .. })) {
                out.push(Token { tok: Tok::Sub, pos: i });
                out.push(Token { tok: Tok::LParen, pos: i + 1 });
                i += 2;
                continue;
            }
            // 添字: "w_2" は1つの変数 "w2" にする（直前が1文字の変数のときだけ）
            if chars.get(i) == Some(&'_') {
                let us = i;
                i += 1;
                let ds = i;
                while i < chars.len() && chars[i].is_ascii_digit() {
                    i += 1;
                }
                let digits: String = chars[ds..i].iter().collect();
                match out.last_mut() {
                    Some(Token { tok: Tok::Var(v), .. }) if !digits.is_empty() && v.chars().count() == 1 => {
                        // w₁ は w と同じ座標（4次元目）。w が ∀w∈ℝ² などで動く点なら、その 1 番目の成分
                        if !(v == "w" && digits == "1") || point_w(&chars) {
                            v.push_str(&digits);
                        }
                    }
                    // 括弧の無いギリシャ文字 `psi_12`（[`crate::views::written`] が書く）は、`{psi}_12` と同じ名前
                    Some(Token { tok: Tok::Var(v), .. }) if !digits.is_empty() && is_greek_letter(v) => v.push_str(&digits),
                    // e_1・e_2 は、数 e ではなく名前（単位ベクトルなど。文書 33 の TI10）
                    Some(Token { tok: tok @ Tok::Const(Constant::E), .. }) if !digits.is_empty() => *tok = Tok::Var(format!("e{digits}")),
                    _ => return err("_ の後には数字を書いてください（例: w_2）", us),
                }
            }
            continue;
        }

        // 文字列 "…"（L システムの規則 "F=F+F--F+F"。LaTeX の \text{…}。文書 3 の I0）。中の文字はそのまま
        if c == '"' {
            let Some(len) = chars[i + 1..].iter().position(|&d| d == '"') else {
                return err("文字列の閉じる \" がありません", i);
            };
            out.push(Token { tok: Tok::Str(chars[i + 1..i + 1 + len].iter().collect()), pos: i });
            i += len + 2;
            continue;
        }
        // 集合の計算 `⟪A+B⟫`（views/setmath が包む。文書 26 の SN18）は、集合の名前 1 つ
        if matches!(c, '⟪' | '⟬') {
            let Some((name, end)) = crate::views::setmath::token(&chars, i) else { return err("集合の計算の括弧が閉じていません", i) };
            out.push(Token { tok: Tok::Var(name), pos: i });
            i = end + 1;
            continue;
        }
        // `@名前`（新しい演算子）。名前は英字の並び全部
        if c == '@' {
            let mut end = i + 1;
            while end < chars.len() && chars[end].is_ascii_alphabetic() {
                end += 1;
            }
            if end == i + 1 {
                return err("@ の後には演算子の名前を書いてください", i);
            }
            let name: String = chars[i + 1..end].iter().collect();
            if op_kind(&name).is_none() {
                return err(format!("@{name} という演算子はありません"), i);
            }
            out.push(Token { tok: Tok::Op(name), pos: i });
            i = end;
            continue;
        }
        // `{名前}`: 2 文字以上の名前の変数 1 つ（英字・数字・_ だけ）
        if c == '{' {
            let mut end = i + 1;
            while end < chars.len() && (chars[end].is_alphanumeric() || chars[end] == '_') {
                end += 1;
            }
            if chars.get(end) != Some(&'}') || end == i + 1 {
                return err("{ } の中には名前（英字・数字・_）だけを書いてください", i);
            }
            let name: String = chars[i + 1..end].iter().collect();
            let start = i;
            i = end + 1;
            // 主値の {Log}・{Arg}。自分で決めた名前なら、ふつうの名前のまま
            if let Some(f) = crate::textbook::principal::function(&name) {
                let f: Vec<char> = f.chars().collect();
                if let Some((_, tok)) = f.first().and_then(|c| names.by_first.get(c)).and_then(|l| l.iter().find(|(n, _)| *n == f)) {
                    out.push(Token { tok: tok.clone(), pos: start });
                    continue;
                }
            }
            // 書体の付いた文字の数字の添字 `{cal_C}_4`（\mathcal{C}_4）は、1 つの名前 `cal_C4`（集合の名前。C_1 → C1 と同じ。
            // 成分の取り出しではない。文書 21 の RD5 の 376）
            let font = ["cal_", "scr_", "frak_", "sf_", "tt_"].iter().any(|p| name.starts_with(p));
            // ギリシャ文字などの英字だけの名前の数字の添字 `{omega}_0`（\omega_0）も、1 つの名前 `omega0`（a_1 → a1 と同じ。
            // 数列の項・ベクトルの成分は、展開の段が a1 と同じく読み分ける。文書 21 の RD3）
            let letters = name.chars().all(|c| c.is_ascii_alphabetic());
            if (font || letters) && chars.get(i) == Some(&'_') && chars.get(i + 1).is_some_and(|c| c.is_ascii_digit()) {
                let mut d = i + 1;
                while d < chars.len() && chars[d].is_ascii_digit() {
                    d += 1;
                }
                let digits: String = chars[i + 1..d].iter().collect();
                out.push(Token { tok: Tok::Var(format!("{name}{digits}")), pos: start });
                i = d;
                continue;
            }
            out.push(Token { tok: Tok::Var(name), pos: start });
            // 添字: `{vec_b}_(k)`・`{vec_b}_2`（成分の取り出し。数字だけでも、名前には足さない）
            if chars.get(i) == Some(&'_') {
                let mut d = i + 1;
                while d < chars.len() && chars[d].is_ascii_digit() {
                    d += 1;
                }
                if chars.get(i + 1) == Some(&'(') {
                    out.push(Token { tok: Tok::Sub, pos: i });
                    i += 1;
                } else if d > i + 1 {
                    let digits: String = chars[i + 1..d].iter().collect();
                    out.push(Token { tok: Tok::Sub, pos: i });
                    out.push(Token { tok: Tok::LParen, pos: i });
                    out.push(Token { tok: Tok::Num(digits.parse().unwrap_or(0.0)), pos: i + 1 });
                    out.push(Token { tok: Tok::RParen, pos: d });
                    i = d;
                }
            }
            continue;
        }

        let tok = match c {
            '+' => Tok::Plus,
            '-' | '−' => Tok::Minus,
            // • は、宣言が無ければ積（あれば `operations` が、読む前に内部の記号に替える。文書 43）
            '*' | '·' | '•' => Tok::Star,
            '⊛' => Tok::Ast,
            '×' => Tok::Cross,
            '∘' => Tok::Compose,
            // 貼り付けた ⋯（U+22EF）・⋱（U+22F1）も同じ …（文書 19 の D1）
            '…' | '⋯' | '⋱' => Tok::Ellipsis,
            '∧' | '∨' | '¬' | '⇒' | '⇐' | '⇔' | '⊕' | '⊙' | '⊼' | '⊽' | '∩' | '∪' | '∖' | '△' | '∈' | '∉' | '∋' | '≠' | '⊤' | '⊥' | '∅' | 'ℝ'
            | 'ℤ' | 'ℕ' | 'ℂ' | 'ℚ' | '⦃' | '∣' | '∤' | '⦄' | 'ᶜ' | '∁' | '∂' => Tok::Sym(c),
            // 記号の関係 x ∼ y・x ≼ y（LaTeX の \sim・\preceq・\prec・\succeq・\succ。文書 13 の RL1）
            '∼' | '≼' | '≺' | '≽' | '≻' | '≋' | '≅' | '≃' => Tok::Sym(c),
            // 代数の書き方（文書 32 の BA2。`algebra` が、読む前に書き直す）: 妥当 ⊨・束の演算 ⊓ ⊔・決めた演算 ⋆ ⊞ ⊠ と、記号の添字 ∧_(K)
            '⊨' | '⊭' | '⊓' | '⊔' | '⋆' | '⊞' | '⊠' => Tok::Sym(c),
            // 自分で決めた演算（文書 43）。⊖ は、宣言が無ければ対称差
            '⊖' => Tok::Sym('△'),
            c if crate::operations::is_own(c) || matches!(c, '⋄' | '⊘') => Tok::Sym(c),
            // 微分形式の挿入 X⌟α・X^(♭)・α^(♯)（文書 39 の WF4。`forms` が読む）
            '⌟' | '♭' | '♯' => Tok::Sym(c),
            '_' if chars.get(i + 1) == Some(&'(') => Tok::Sub,
            // 名前の無い関数 x ↦ x + 1（一般の定義の引数だけ。`generic` が、読む前に関数の名前に替える。文書 29）
            '↦' => Tok::Sym(c),
            // 集合の包含（Σ の添字の条件 J ⊆ S。行の全体の包含の主張は claim::sets が字句の前に読む）と、
            // 行列のクロネッカー積 A ⊗ B（文書 21 の RD14・D20・D21）
            c if SUBSET_CHARS.contains(c) || c == '⊗' => Tok::Sym(c),
            // 度 x^(°)・x°（x·π/180。底が集合なら内部。文書 11 の BD3）
            '°' => Tok::Sym(c),
            // 無限大（積分の端など）
            '∞' => Tok::Num(f64::INFINITY),
            '±' => Tok::PlusMinus,
            '∓' => Tok::MinusPlus,
            '.' if chars.get(i + 1) == Some(&'.') && chars.get(i + 2) == Some(&'.') => {
                out.push(Token { tok: Tok::Ellipsis, pos: i });
                i += 3;
                continue;
            }
            '\'' | '′' => Tok::Prime,
            '%' if chars.get(i + 1) == Some(&'%') => {
                out.push(Token { tok: Tok::Mod, pos: i });
                i += 2;
                continue;
            }
            // 共役 z^∗（LaTeX の `^{\ast}`。展開の段で conj にする）
            '∗' => Tok::Var("∗".into()),
            // 転置 Aᵀ は A^T と同じ。† は ^† の形で使う（共役転置）
            'ᵀ' => {
                out.push(Token { tok: Tok::Caret, pos: i });
                Tok::Var("T".into())
            }
            '†' => Tok::Var(c.to_string()),
            ';' => Tok::Semi,
            '⟦' => Tok::LMat,
            '⟧' => Tok::RMat,
            '/' | '÷' => Tok::Slash,
            '^' => Tok::Caret,
            '!' => Tok::Bang,
            '(' => Tok::LParen,
            '[' => Tok::LBracket,
            ']' => Tok::RBracket,
            ')' => Tok::RParen,
            ',' => Tok::Comma,
            '=' | '＝' => Tok::Rel(Rel::Eq),
            '≤' | '≦' => Tok::Rel(Rel::Le),
            '≥' | '≧' => Tok::Rel(Rel::Ge),
            '<' | '＜' | '>' | '＞' => {
                let less = matches!(c, '<' | '＜');
                if matches!(chars.get(i + 1), Some('=' | '＝')) {
                    out.push(Token { tok: Tok::Rel(if less { Rel::Le } else { Rel::Ge }), pos: i });
                    i += 2;
                    continue;
                }
                Tok::Rel(if less { Rel::Lt } else { Rel::Gt })
            }
            _ => return err(format!("使えない文字 '{c}' があります"), i),
        };
        out.push(Token { tok, pos: i });
        i += 1;
    }
    out.push(Token { tok: Tok::Eof, pos: chars.len() });
    psi_names(&mut out, &chars);
    Ok(out)
}

/// 引数の続かない ψ（$\psi=(1,i)$・$\psi^*\psi$・$\lvert\psi\rvert$）は、ディガンマ関数でなく文字の名前。`psi(x)`・`psi^(2)(x)`・`psi x` は今までどおり
fn psi_names(toks: &mut [Token], chars: &[char]) {
    for k in 0..toks.len() {
        if toks[k].tok != Tok::Func(Func::Digamma) || !matches!(chars.get(toks[k].pos), Some('p' | 'ψ')) {
            continue;
        }
        let mut next = k + 1;
        if toks.get(next).is_some_and(|t| t.tok == Tok::Caret) {
            next += 1;
            if toks.get(next).is_some_and(|t| t.tok == Tok::LParen) {
                let mut depth = 0;
                while let Some(t) = toks.get(next) {
                    depth += i32::from(t.tok == Tok::LParen) - i32::from(t.tok == Tok::RParen);
                    next += 1;
                    if depth == 0 {
                        break;
                    }
                }
            } else {
                next += 1;
            }
        }
        let argument = match toks.get(next).map(|t| &t.tok) {
            Some(Tok::LParen | Tok::Num(_) | Tok::Var(_) | Tok::Const(_) | Tok::Prime | Tok::Recip(..)) => true,
            Some(Tok::Func(f)) => *f != Func::Digamma,
            _ => false,
        };
        if !argument {
            toks[k].tok = Tok::Var(PSI.into());
        }
    }
}

// ---------------------------------------------------------------------------
// 構文解析（トークン列 → 構文木）
//
// 優先順位（弱い順）:
//   expr  := term (('+' | '-') term)*
//   term  := unary (('*' | '/' | 暗黙の掛け算) unary)*
//   unary := ('-' | '+') unary | power
//   power := primary '!'* ('^' unary)?     ← 右結合: 2^3^2 = 2^(3^2)、x! は階乗
//   primary := 数値 | 変数 | 定数 | 関数呼び出し | '(' expr ')'
// ---------------------------------------------------------------------------

struct Parser<'a> {
    toks: Vec<Token>,
    i: usize,
    /// 定義された関数の名前（直後の `(` を呼び出しとして読む）
    names: &'a [String],
    /// 中置で読む関係の名前（2 つ組・4 つ組の集合として定義された 1 文字の名前と、記号 ∼ ≼ など。文書 13 の RL1）。
    /// 式の暗黙の掛け算はこの名前の前で止まり、論理式の原子が `左 R 右` を `(左, 右) ∈ R` にする
    rels: std::rc::Rc<Vec<String>>,
    /// 連分数の記法 `[a₀; a₁, …]` が使った … の字句の位置（文書 19 の EL6。式の中に … を残さないので、読み分けの位置から除く）
    cfrac_dots: Vec<usize>,
    /// 集合・∃・⋃ が束縛している名前の作用域（文書 26 の SN3。論理式を読むときだけ。[`crate::bound::scopes`]）
    bound: Vec<crate::bound::Scope>,
    /// 微分の後ろの呼び出しから作った点での値: 式に置いた形と `@at` の節（[`at_point`]。その外側の微分は、点を入れる前にする）
    values_at: Vec<(Expr, Expr)>,
    /// 2⁵³ を超える整数の字句の、もとの桁の並び（余りを正確に取るため。[`crate::modular`]）
    literals: crate::modular::Literals,
}

impl Parser<'_> {
    fn peek(&self) -> &Tok {
        &self.toks[self.i].tok
    }
    fn pos(&self) -> usize {
        self.toks[self.i].pos
    }
    /// $\prod_ka_k\prod_kb_k$ の、2 つ目の Π・Σ からは 1 つ目の中身でない（$\prod_k\bigl(a_k\prod_kb_k\bigr)$ とは値が違う）。
    /// 字句 `from` から読んだ中身 `body` を、1 つ目の中身と残りに。括弧で囲んだ中身・番号 `index` を使う $\prod_ia_i\prod_jb_{ij}$・
    /// 中身がすぐ次の Π の $\prod_i\prod_j$ は、今までどおり入れ子（None）
    fn next_product(&self, body: &Expr, from: usize, index: &[String]) -> Option<(Expr, Expr)> {
        fn leads(e: &Expr) -> bool {
            match e {
                Expr::Binder { op, .. } => op == "sum" || op == "prod",
                Expr::Op { op, .. } => op == "sumset" || op == "prodset",
                Expr::Bin(BinOp::Mul, a, _) => leads(a),
                _ => false,
            }
        }
        let Expr::Bin(BinOp::Mul, own, rest) = body else { return None };
        if !leads(rest) || index.iter().any(|v| rest.uses_var(v)) {
            return None;
        }
        // 2 つ目の記号が、括弧の中にあれば分けない
        let mut depth = 0;
        let open = self.toks[from..self.i].iter().enumerate().any(|(k, t)| {
            match &t.tok {
                Tok::LParen => depth += 1,
                Tok::RParen => depth -= 1,
                Tok::Op(n) if k > 0 && depth == 0 => return matches!(n.as_str(), "sum" | "prod" | "sumset" | "prodset"),
                _ => {}
            }
            false
        });
        open.then(|| ((**own).clone(), (**rest).clone()))
    }
    fn next(&mut self) -> Token {
        let t = self.toks[self.i].clone();
        if self.i < self.toks.len() - 1 {
            self.i += 1;
        }
        t
    }
    fn expect(&mut self, tok: Tok, what: &str) -> Result<(), ParseError> {
        if *self.peek() == tok {
            self.next();
            Ok(())
        } else if matches!(self.peek(), Tok::Rel(_)) {
            err("=・≤ などは、括弧の外に書いてください", self.pos())
        } else {
            err(format!("{what} が必要です"), self.pos())
        }
    }

    fn expr(&mut self) -> Result<Expr, ParseError> {
        let mut lhs = self.term()?;
        // 極限の項が出てからの項の並び（極限の無い式では、写しを作らない）
        let limit = |e: &Expr| matches!(e, Expr::Binder { op, .. } if op == "lim" || op == "seqlim");
        let mut parts = if limit(&lhs) { vec![(BinOp::Add, lhs.clone())] } else { Vec::new() };
        let mut plain = true;
        loop {
            let op = match self.peek() {
                Tok::Plus => BinOp::Add,
                Tok::Minus => BinOp::Sub,
                Tok::PlusMinus | Tok::MinusPlus => {
                    let op = if *self.peek() == Tok::PlusMinus { "pm" } else { "mp" };
                    self.next();
                    let rhs = self.term()?;
                    lhs = Expr::Op { op: op.into(), args: vec![lhs, rhs] };
                    plain = false;
                    continue;
                }
                // 行列の直和 A ⊕ B（ブロック対角。文書 21 の RD14・D21）: 左が行列（行列の括弧・行列の名前・⊗・⊕ の結果）のときだけ。
                // ほかの ⊕ は論理式の XOR（文書 9）のまま、ここでは読まない
                Tok::Sym('⊕') if matrix_like(&lhs) => {
                    self.next();
                    let rhs = self.term()?;
                    lhs = Expr::Op { op: DIRECT_SUM.into(), args: vec![lhs, rhs] };
                    plain = false;
                    continue;
                }
                _ if plain && parts.len() > 1 => return Ok(wide_limits(parts)),
                _ => return Ok(lhs),
            };
            self.next();
            let rhs = self.term()?;
            if parts.is_empty() && limit(&rhs) {
                parts.push((BinOp::Add, lhs.clone()));
            }
            if !parts.is_empty() {
                parts.push((op, rhs.clone()));
            }
            lhs = Expr::Bin(op, Box::new(lhs), Box::new(rhs));
        }
    }

    /// 微分の掛かる項。関数 1 つのすぐ後ろに次の微分が続く積 $\partial_sf(s,t)\cdot\partial_tg(s,t)$・$\frac{d}{dt}a(t)\cdot\frac{d}{dt}b(t)$ は、
    /// 微分どうしの積（積の全体を微分しない）。$\frac{d}{dx}x\frac{d}{dx}f$ のように式の続くものと、$\frac d{dx}f(x)g(x)$ は、今までどおり項の全部
    fn derivand(&mut self) -> Result<Expr, ParseError> {
        let (from, dots, values) = (self.i, self.cfrac_dots.len(), self.values_at.len());
        if let Ok(own) = self.unary() {
            let function = match &own {
                Expr::Apply { .. } | Expr::Prime { .. } => true,
                Expr::Var(n) | Expr::Index { name: n, .. } => self.names.contains(n),
                Expr::Binder { op, .. } => op == "diff",
                _ => false,
            };
            let next = if *self.peek() == Tok::Star { self.i + 1 } else { self.i };
            if function && matches!(self.toks.get(next).map(|t| &t.tok), Some(Tok::Op(o)) if o == "diff") {
                return Ok(own);
            }
        }
        self.i = from;
        self.cfrac_dots.truncate(dots);
        self.values_at.truncate(values);
        self.term()
    }

    fn term(&mut self) -> Result<Expr, ParseError> {
        let mut lhs = self.unary()?;
        loop {
            let op = match self.peek() {
                // ⋆ は、定義の行が無ければ積（あれば `algebra` が先に関数の呼び出しにする）
                Tok::Star | Tok::Sym('⋆') => {
                    self.next();
                    BinOp::Mul
                }
                // f ∗ g（文書 25 の D6）: 両側が関数の名前・畳み込みの結果なら畳み込みの節、ほかは * と同じ積
                // （積と読んだ印は、行の文に ⊛ があることから views::signal::star_note が出す）
                Tok::Ast => {
                    self.next();
                    if self.names_function(&lhs) {
                        let rhs = self.unary()?;
                        lhs = if self.names_function(&rhs) {
                            Expr::Op { op: CONVOLVE.into(), args: vec![lhs, rhs] }
                        } else {
                            Expr::Bin(BinOp::Mul, Box::new(lhs), Box::new(rhs))
                        };
                        continue;
                    }
                    BinOp::Mul
                }
                Tok::Slash => {
                    self.next();
                    BinOp::Div
                }
                Tok::Mod => {
                    let pos = self.pos();
                    self.next();
                    let rhs = self.unary()?;
                    lhs = self.remainder(vec![lhs, rhs], pos)?;
                    continue;
                }
                Tok::Cross | Tok::Compose => {
                    let op = if *self.peek() == Tok::Cross { "cross" } else { "compose" };
                    self.next();
                    let rhs = self.unary()?;
                    lhs = match rhs {
                        // f ∘ g(x) は (f ∘ g)(x)（#336）。関数の呼び出しを、合成した関数の当てはめ（並べた積。`(f ∘ g)(x)` と同じ形）にする
                        Expr::Apply { name, primes: 0, mut args } if op == "compose" && !args.is_empty() => {
                            let arg = if args.len() == 1 { args.remove(0) } else { Expr::Tuple(args) };
                            let f = Expr::Op { op: op.into(), args: vec![lhs, Expr::Var(name)] };
                            Expr::Bin(BinOp::Mul, Box::new(f), Box::new(arg))
                        }
                        rhs => Expr::Op { op: op.into(), args: vec![lhs, rhs] },
                    };
                    continue;
                }
                // クロネッカー積 A ⊗ B（文書 21 の RD14・D21。行列どうしだけ。値の種類は展開の段で見る）
                Tok::Sym('⊗') => {
                    self.next();
                    let rhs = self.unary()?;
                    lhs = Expr::Op { op: KRONECKER.into(), args: vec![lhs, rhs] };
                    continue;
                }
                // 関係の名前（x R y の R）の前では、掛け算にせず項を終える（文書 13 の RL1）
                Tok::Var(n) if self.rels.contains(n) => return Ok(lhs),
                // 次に値が始まるなら暗黙の掛け算
                // … も値の始まり（並べた積 `((4)/(3))…`・`…x`。文書 19 の EL1）
                Tok::Num(_) | Tok::Var(_) | Tok::Const(_) | Tok::Func(_) | Tok::Recip(..) | Tok::LParen | Tok::LBracket | Tok::Op(_) | Tok::LMat | Tok::Ellipsis => {
                    BinOp::Mul
                }
                _ => return Ok(lhs),
            };
            let mut rhs = self.unary()?;
            // × は掛け算 · より強く結ぶ: u·v×w = u·(v×w)（スカラー三重積。#335）。÷ の後は今までどおり左から（6/2×3 = 9）
            if op == BinOp::Mul {
                while *self.peek() == Tok::Cross {
                    self.next();
                    let w = self.unary()?;
                    rhs = Expr::Op { op: "cross".into(), args: vec![rhs, w] };
                }
            }
            lhs = Expr::Bin(op, Box::new(lhs), Box::new(rhs));
        }
    }

    /// 余り `a mod m`。大きなべき・逆元のある数だけの式は、ここで正確に計算する（[`crate::modular`]）
    fn remainder(&self, args: Vec<Expr>, pos: usize) -> Result<Expr, ParseError> {
        if let [a, m] = args.as_slice() {
            match crate::modular::fold(a, m, &self.literals) {
                Some(Ok(v)) => return Ok(Expr::Num(v)),
                Some(Err(message)) => return err(message, pos),
                None => {}
            }
            if let Some(e) = crate::modular::inverse_call(a, m) {
                return Ok(e);
            }
        }
        Ok(Expr::Call(Func::Mod, args))
    }

    /// `⊛` の片側が関数そのもの（呼び出しの値でなく）か: 定義した名前・その導関数・畳み込みの結果・引数の無い指示関数 `{one_A}`。
    /// 数・スライダー・`f(x)` は関数でない（積のまま）。値が本当に関数かは、展開の段（`views::signal::convolve`）が見る
    fn names_function(&self, e: &Expr) -> bool {
        match e {
            Expr::Var(n) | Expr::Prime { name: n, .. } => self.names.contains(n) || n.starts_with("one_"),
            Expr::Op { op, .. } => op == CONVOLVE,
            _ => false,
        }
    }

    fn unary(&mut self) -> Result<Expr, ParseError> {
        match self.peek() {
            Tok::Minus => {
                self.next();
                Ok(Expr::Neg(Box::new(self.unary()?)))
            }
            Tok::Plus => {
                self.next();
                self.unary()
            }
            Tok::PlusMinus | Tok::MinusPlus => {
                let op = if *self.peek() == Tok::PlusMinus { "pm" } else { "mp" };
                self.next();
                Ok(Expr::Op { op: op.into(), args: vec![self.unary()?] })
            }
            _ => self.power(),
        }
    }

    fn power(&mut self) -> Result<Expr, ParseError> {
        let base = self.primary()?;
        self.after_primary(base)
    }

    fn after_primary(&mut self, base: Expr) -> Result<Expr, ParseError> {
        self.postfixes(base, false)
    }

    /// 括弧の式・絶対値の導関数 `(x^x)'`・`abs(x)'`（文書 33 の TI13）: 式の文字が x か t の 1 つだけのとき、その文字で微分する。
    /// 未知関数 y の入る `(y^2)'`・行列の `(AB)'`・関数の `(f+g)'(x)` は、何で微分するかが式からは決まらないので読まない
    fn derived(&mut self, e: Expr) -> Result<Expr, ParseError> {
        let order = self.toks[self.i..].iter().take_while(|t| t.tok == Tok::Prime).count();
        if order == 0 {
            return Ok(e);
        }
        let mut vars = Vec::new();
        e.collect_vars(&mut vars);
        vars.retain(|v| is_coordinate_letter(v));
        vars.dedup();
        let called = matches!(self.toks.get(self.i + order).map(|t| &t.tok), Some(Tok::LParen));
        let [var] = vars.as_slice() else { return Ok(e) };
        if called || !matches!(var.as_str(), "x" | "t") || matches!(e, Expr::Tuple(_)) {
            return Ok(e);
        }
        let var = var.clone();
        self.i += order;
        let args = if order == 1 { Vec::new() } else { vec![Expr::Num(order as f64)] };
        Ok(Expr::Binder { op: "diff".into(), var, args, body: Box::new(e) })
    }

    /// 階乗・度・べき。`grouped` は `base` が括弧の中身（`A(B)^2` の B）で、名前だけでも `f^2(x)`・`f^{(n)}` の頭に読まないとき
    fn postfixes(&mut self, mut base: Expr, grouped: bool) -> Result<Expr, ParseError> {
        // 階乗 x! = Γ(x + 1)。累乗より先に計算する（3!^2 = (3!)^2）
        // 続けて書いた !! は二重階乗（5!! = 5·3·1 = 15。#331）。(5!)! と書けば階乗の階乗
        while *self.peek() == Tok::Bang {
            let at = self.pos();
            self.next();
            if *self.peek() == Tok::Bang && self.pos() == at + 1 {
                self.next();
                base = double_factorial(base);
                continue;
            }
            let arg = Expr::Bin(BinOp::Add, Box::new(base), Box::new(Expr::Num(1.0)));
            base = Expr::Call(Func::Gamma, vec![arg]);
        }
        // n 階導関数 f^{(n)}(x)・y^{(4)}（括弧 2 重の整数の指数 `^((n))`。#330）。括弧 1 重の f^(2)(x)・sin^(2)(x) は今までどおり累乗
        if let (Expr::Var(name), false) = (&base, grouped) {
            if let Some((n, len)) = self.paren_order().filter(|(n, _)| (1..=255).contains(n)) {
                let (name, order) = (name.clone(), n as u8);
                for _ in 0..len {
                    self.next();
                }
                let e = if self.names.contains(&name) && *self.peek() == Tok::LParen {
                    self.next();
                    let args = self.args_until(Tok::RParen, "閉じ括弧 ')'")?;
                    Expr::Apply { name, primes: order, args }
                } else {
                    Expr::Prime { name, order }
                };
                return self.after_primary(e);
            }
        }
        // 回数が文字の導関数 f^{(k)}(a)（`f^((k))(a)`。テイラー級数の Σ f^{(k)}(a)/k!。文書 33 の TS6）。前は f(a) の k 乗と読んで、黙って違う値だった
        if let (Expr::Var(name), false) = (&base, grouped) {
            if self.names.contains(name) && !crate::expand::is_factor_name(name) {
                let name = name.clone();
                if let Some(e) = self.derivative_of_order(&name)? {
                    return self.after_primary(e);
                }
            }
        }
        // 度 x^(°)・x^°・x°（x·π/180。LaTeX の x^{\circ}）。底が集合なら内部（[`set_of_expr`] が形で読み分ける。文書 11 の BD3）
        loop {
            let at = |k: usize| self.toks.get(self.i + k).map(|t| &t.tok);
            let skip = match (at(0), at(1), at(2), at(3)) {
                (Some(Tok::Sym('°')), ..) => 1,
                (Some(Tok::Caret), Some(Tok::Sym('°')), ..) => 2,
                (Some(Tok::Caret), Some(Tok::LParen), Some(Tok::Sym('°')), Some(Tok::RParen)) => 4,
                _ => break,
            };
            for _ in 0..skip {
                self.next();
            }
            base = degrees(base);
        }
        // クロネッカー積の累乗 A^(⊗n)（LaTeX の A^{\otimes n}。文書 21 の RD14・D21）
        if *self.peek() == Tok::Caret {
            let at = |k: usize| self.toks.get(self.i + k).map(|t| &t.tok);
            let paren = match (at(1), at(2)) {
                (Some(Tok::LParen), Some(Tok::Sym('⊗'))) => Some(true),
                (Some(Tok::Sym('⊗')), _) => Some(false),
                _ => None,
            };
            if let Some(paren) = paren {
                for _ in 0..if paren { 3 } else { 2 } {
                    self.next();
                }
                let n = if paren { self.expr()? } else { self.unary()? };
                if paren {
                    self.expect(Tok::RParen, "閉じ括弧 ')'")?;
                }
                return self.after_primary(Expr::Op { op: KRONECKER_POWER.into(), args: vec![base, n] });
            }
        }
        // くり返しの合成 f^(∘3)(x) = f(f(f(x)))（LaTeX の f^{\circ 3}）
        if let (Expr::Var(name), Tok::Caret, false) = (&base, self.peek(), grouped) {
            let at = |k: usize| self.toks.get(self.i + k).map(|t| &t.tok);
            if (at(1), at(2)) == (Some(&Tok::LParen), Some(&Tok::Compose)) && self.names.contains(name) && !crate::expand::is_factor_name(name) {
                let name = name.clone();
                return self.iterated(name);
            }
        }
        // 下降階乗 x^(@under(k))・上昇階乗 x^(@over(k))（文書 41 の CG4）
        if let Some(e) = self.factorial_power(&base)? {
            return self.after_primary(e);
        }
        // 行列の成分ごとのべき A^(∘2)（文書 37 の LN1）
        if (self.peek(), self.toks.get(self.i + 1).map(|t| &t.tok), self.toks.get(self.i + 2).map(|t| &t.tok)) == (&Tok::Caret, Some(&Tok::LParen), Some(&Tok::Compose)) {
            self.i += 3;
            let n = self.expr()?;
            self.expect(Tok::RParen, "閉じ括弧 ')'")?;
            return self.after_primary(Expr::Op { op: "hadamardpow".into(), args: vec![base, n] });
        }
        // 擬似逆行列 A^(+)（文書 30 の DF4）: 底が関数でない定義の名前か、行列・括弧の式のときだけ
        if *self.peek() == Tok::Caret {
            let at = |k: usize| self.toks.get(self.i + k).map(|t| &t.tok);
            let plus = (at(1), at(2), at(3)) == (Some(&Tok::LParen), Some(&Tok::Plus), Some(&Tok::RParen));
            let matrix = match &base {
                Expr::Var(n) => self.names.contains(n) && crate::expand::may_be_factor(n) || crate::relation::closure::is_relation(n),
                Expr::Matrix { .. } => true,
                Expr::Num(_) | Expr::Tuple(_) => false,
                _ => true,
            };
            if plus && matrix {
                self.i += 4;
                return self.after_primary(Expr::Op { op: "pinv".into(), args: vec![base] });
            }
        }
        if *self.peek() == Tok::Caret {
            self.next();
            let exp = self.unary()?;
            // f^2(x) は呼び出し結果のべき。f^(-1)(x) は既存の逆関数の記法を保つ。
            // 関数でない定義（行列など）の A^T(1, 0)・A^2(1, 1) は、べきと後ろの括弧の積（#382）
            if *self.peek() == Tok::LParen && !grouped {
                let callable = match &base {
                    Expr::Var(name) if !exp.is_minus_one() => Some((name, 0)),
                    Expr::Prime { name, order } => Some((name, *order)),
                    _ => None,
                };
                if let Some((name, primes)) = callable.filter(|(name, _)| self.names.contains(name) && !crate::expand::is_factor_name(name)) {
                    self.next();
                    let args = self.args_until(Tok::RParen, "閉じ括弧 ')'")?;
                    // 力学系の教科書では f^n が n 回の合成なので、どちらに読んだかを残す（文書 33 の TI10）
                    if primes == 0 && args.len() == 1 {
                        let (f, n, x) = (crate::ellipsis::tex_of(&Expr::Var(name.clone())), crate::ellipsis::tex_of(&exp), crate::ellipsis::tex_of(&args[0]));
                        let (f, n, x) = (f.trim(), n.trim(), x.trim());
                        crate::ellipsis::record_note(format!(
                            r"{f}^{{{n}}}\left({x}\right)\ \text{{を累乗}}\ {f}\left({x}\right)^{{{n}}}\ \text{{と読みました（くり返しの合成は}}\ {f}^{{\circ {n}}}\left({x}\right)\text{{）}}"
                        ));
                    }
                    let call = Expr::Apply { name: name.clone(), primes, args };
                    return self.after_primary(Expr::Bin(BinOp::Pow, Box::new(call), Box::new(exp)));
                }
            }
            return Ok(Expr::Bin(BinOp::Pow, Box::new(base), Box::new(exp)));
        }
        Ok(base)
    }

    /// `f` の後の `^((k))(引数)`（括弧 2 重の指数で、数 1 つでない）: 微分の回数が式の導関数 [`ORDERED_DERIVATIVE`]。この形でなければ、何も読まない
    fn derivative_of_order(&mut self, name: &str) -> Result<Option<Expr>, ParseError> {
        let at = |k: usize| self.toks.get(self.i + k).map(|t| &t.tok);
        if (at(0), at(1), at(2)) != (Some(&Tok::Caret), Some(&Tok::LParen), Some(&Tok::LParen)) {
            return Ok(None);
        }
        // 内側の括弧が外側の括弧の全体で、すぐ後に引数が続くか
        let mut depth = 0usize;
        let mut end = 2;
        loop {
            match at(end) {
                Some(Tok::LParen) => depth += 1,
                Some(Tok::RParen) => depth -= 1,
                None => return Ok(None),
                _ => {}
            }
            if depth == 0 {
                break;
            }
            end += 1;
        }
        if (at(end + 1), at(end + 2)) != (Some(&Tok::RParen), Some(&Tok::LParen)) {
            return Ok(None);
        }
        self.i += 3;
        let order = self.expr()?;
        self.expect(Tok::RParen, "閉じ括弧 ')'")?;
        self.expect(Tok::RParen, "閉じ括弧 ')'")?;
        self.next();
        let args = self.args_until(Tok::RParen, "閉じ括弧 ')'")?;
        Ok(Some(Expr::Op { op: ORDERED_DERIVATIVE.into(), args: vec![Expr::Apply { name: name.into(), primes: 0, args }, order] }))
    }

    /// `f` の後の `^(∘n)`（と、あれば引数）。n は数かスライダー
    fn iterated(&mut self, name: String) -> Result<Expr, ParseError> {
        let pos = self.pos();
        self.i += 3;
        let count = self.expr()?;
        self.expect(Tok::RParen, "閉じ括弧 ')'")?;
        let n = match &count {
            Expr::Num(v) => Some(*v),
            Expr::Var(s) if crate::expand::is_slider(s) => {
                crate::expand::note_params(std::slice::from_ref(s));
                crate::expand::sliders().get(s).map(|v| v.re)
            }
            _ => None,
        };
        let Some(n) = n.filter(|n| *n >= 0.0 && n.fract() == 0.0 && *n <= 1000.0) else {
            return err(format!("くり返しの合成 {name}^(∘n) の n は、0 から 1000 までの整数（か、整数のスライダー）にしてください"), pos);
        };
        let n = n as usize;
        if *self.peek() != Tok::LParen {
            // f^(∘3) だけなら、合成した関数 f ∘ f ∘ f
            let f = Expr::Var(name);
            return match n {
                0 => err("恒等写像 f^(∘0) は、引数を付けて書いてください".to_string(), pos),
                _ => Ok((1..n).fold(f.clone(), |g, _| Expr::Op { op: "compose".into(), args: vec![f.clone(), g] })),
            };
        }
        self.next();
        let args = self.args_until(Tok::RParen, "閉じ括弧 ')'")?;
        if !crate::expand::iteration_fits(&name, n, &args) {
            return err(format!("{name} を {n} 回合成した式が大きくなりすぎます（回数を減らしてください）"), pos);
        }
        let e = if n == 0 {
            if args.len() == 1 { args.into_iter().next().unwrap_or(Expr::Num(0.0)) } else { Expr::Tuple(args) }
        } else {
            (1..n).fold(Expr::Apply { name: name.clone(), primes: 0, args }, |e, _| Expr::Apply { name: name.clone(), primes: 0, args: vec![e] })
        };
        self.after_primary(e)
    }

    /// 今の字句から `^((n))`・`^((-n))`（括弧 2 重の整数の指数。LaTeX の f^{(2)}・\sin^{(-1)} がこの形で届く）なら、
    /// その整数と、`^` からの字句の数。導関数の階数・逆関数の書き方として読む（#330・#337）
    fn paren_order(&self) -> Option<(i64, usize)> {
        let at = |k: usize| self.toks.get(self.i + k).map(|t| &t.tok);
        if at(0)? != &Tok::Caret || at(1)? != &Tok::LParen || at(2)? != &Tok::LParen {
            return None;
        }
        let (neg, k) = if at(3)? == &Tok::Minus { (true, 4) } else { (false, 3) };
        let &Tok::Num(n) = at(k)? else { return None };
        if at(k + 1)? != &Tok::RParen || at(k + 2)? != &Tok::RParen || n.fract() != 0.0 || n > 1e6 {
            return None;
        }
        Some((if neg { -(n as i64) } else { n as i64 }, k + 3))
    }

    fn primary(&mut self) -> Result<Expr, ParseError> {
        let t = self.next();
        match t.tok {
            Tok::Num(n) => Ok(Expr::Num(n)),
            Tok::Str(s) => Ok(Expr::Text(s)),
            Tok::Var(v) => self.after_name(v),
            Tok::Op(name) => self.op(name, t.pos),
            Tok::LMat => self.matrix(t.pos),
            Tok::Const(c) => Ok(Expr::Const(c)),
            // 「…」の略記（文書 19）。どこでも項として読み、意味は式を読んだ後の `ellipsis::resolve` が置き場所で決める
            // （リストの要素 `[1, 2, …, 10]` は今までどおり展開の段が等差に並べる）
            Tok::Ellipsis => Ok(Expr::Op { op: "ellipsis".into(), args: Vec::new() }),
            Tok::LBracket => {
                let first = self.expr()?;
                // セミコロンがあれば連分数の記法 [a₀; a₁, a₂, …]（文書 19 の EL6・D16）
                if *self.peek() == Tok::Semi {
                    return self.continued_fraction(first, t.pos);
                }
                // 右に並べた行列 [A∣b]・[A∣I]（文書 37 の LN3）
                if *self.peek() == Tok::Sym('∣') {
                    let mut items = vec![first];
                    while *self.peek() == Tok::Sym('∣') {
                        self.next();
                        items.push(self.expr()?);
                    }
                    self.expect(Tok::RBracket, "閉じ括弧 ']'")?;
                    return Ok(Expr::Op { op: "beside".into(), args: items });
                }
                let mut items = vec![first];
                while *self.peek() == Tok::Comma {
                    self.next();
                    items.push(self.expr()?);
                }
                self.expect(Tok::RBracket, "閉じ括弧 ']'")?;
                Ok(Expr::list(items))
            }
            Tok::LParen => {
                // 足し算でない積分 (C)∫ f dν・(S)∫ f dν（文書 41 の CG8）
                if let Some(e) = self.nonadditive()? {
                    return Ok(e);
                }
                // 測度の式と集合 (μ × ν)([0,1]×[0,1])（文書 28 の 2.6）
                if let Some(e) = self.measure_group()? {
                    return Ok(e);
                }
                let e = self.expr()?;
                // カンマが続けば組 (a, b, c)
                if *self.peek() == Tok::Comma {
                    let mut items = vec![e];
                    while *self.peek() == Tok::Comma {
                        self.next();
                        items.push(self.expr()?);
                    }
                    self.expect(Tok::RParen, "閉じ括弧 ')'")?;
                    return Ok(Expr::Tuple(items));
                }
                self.expect(Tok::RParen, "閉じ括弧 ')'")?;
                if let Some(value) = self.group_derivative(&e)? {
                    return Ok(value);
                }
                if let Some(value) = self.composed_at(&e)? {
                    return Ok(value);
                }
                let e = self.derived(e)?;
                // (∇f)(1, 2)・(∂_x f)(1, 2) は点での値（後ろの括弧との積ではない）
                if *self.peek() == Tok::LParen {
                    if let Some(value) = self.derivative_then_point(&e)? {
                        return Ok(value);
                    }
                }
                Ok(e)
            }
            // ψ(x) = … と定義した ψ は、digamma でなく定義の関数（波動関数の書き方。#333）
            Tok::Func(Func::Digamma) if self.names.iter().any(|n| n == PSI) => self.after_name(PSI.into()),
            Tok::Func(f) => match self.notation_call(f)? {
                Some(e) => Ok(e),
                None if f == Func::Abs => self.call(f, t.pos).and_then(|e| self.derived(e)),
                None => self.call(f, t.pos),
            },
            Tok::Recip(f, inner) => self.reciprocal_call(f, inner, t.pos),
            Tok::Eof => err("式が途中で終わっています", t.pos),
            _ => err("ここに値が必要です", t.pos),
        }
    }

    /// 連分数の記法 `[a₀; a₁, a₂, …]` の `;` から `]` まで（`a0` は読んだ a₀、`pos` は `[` の位置）。
    /// 項の後ろに、周期の上線（`latex.ts` は `\overline{…}` を `conj(…)` にする。連分数の括弧の中は共役でなく周期）か … を 1 つ置ける。
    /// 式は `ellipsis::cfrac` が作る
    fn continued_fraction(&mut self, a0: Expr, pos: usize) -> Result<Expr, ParseError> {
        use crate::ellipsis::cfrac;
        self.next();
        let (mut terms, mut period, mut dots) = (Vec::new(), None, false);
        if *self.peek() == Tok::RBracket {
            return err(cfrac::EMPTY, pos);
        }
        loop {
            let at = self.pos();
            let overline = *self.peek() == Tok::Func(Func::Conj) && self.toks.get(self.i + 1).is_some_and(|t| t.tok == Tok::LParen);
            // 上線の後ろは重ね書きの … だけ、… の後ろは何も書けない
            if dots || (period.is_some() && *self.peek() != Tok::Ellipsis) {
                return err(cfrac::AFTER_TAIL, at);
            }
            if overline {
                self.next();
                self.next();
                period = Some(self.args_until(Tok::RParen, "閉じ括弧 ')'")?);
            } else if *self.peek() == Tok::Ellipsis {
                self.next();
                self.cfrac_dots.push(at);
                dots = true;
            } else {
                let e = self.expr()?;
                if crate::ellipsis::count(&e) > 0 {
                    return err(cfrac::DOTS_FORM, at);
                }
                terms.push(e);
            }
            if *self.peek() != Tok::Comma {
                break;
            }
            self.next();
        }
        self.expect(Tok::RBracket, "閉じ括弧 ']'")?;
        if period.iter().flatten().any(|e| crate::ellipsis::count(e) > 0) {
            return err(cfrac::DOTS_FORM, pos);
        }
        cfrac::continued_fraction(a0, terms, period, dots).map_err(|message| ParseError { message, pos })
    }

    /// 変数の名前の後: 定義された関数の呼び出し `f(x)`・`f'(x)`、プライム `x'`、添字 `a_(n)`、ふつうの変数
    fn after_name(&mut self, name: String) -> Result<Expr, ParseError> {
        let mut primes: u8 = 0;
        while *self.peek() == Tok::Prime {
            self.next();
            primes = primes.saturating_add(1);
        }
        if self.names.contains(&name) && *self.peek() == Tok::LParen {
            self.next();
            let mut args = self.args_until(Tok::RParen, "閉じ括弧 ')'")?;
            // 関数でない定義（行列・ベクトル・数）の後の括弧は積なので、べき・階乗は括弧だけに掛かる:
            // A(B)^(-1) = A·B^(-1)、X(X^T X)^(-1)（#382）。関数の f(x)^2 は (f(x))^2 のまま
            if primes == 0 && matches!(self.peek(), Tok::Caret | Tok::Bang | Tok::Sym('°')) && crate::expand::is_factor_name(&name) {
                let group = if args.len() == 1 { args.remove(0) } else { Expr::Tuple(args) };
                let group = self.postfixes(group, true)?;
                return Ok(Expr::Bin(BinOp::Mul, Box::new(Expr::Var(name)), Box::new(group)));
            }
            if let Some(product) = at_point::field_times(&name, primes, &args) {
                return Ok(product);
            }
            return Ok(Expr::Apply { name, primes, args });
        }
        // atan2(y, x)（textbook/principal.rs）
        if primes == 0 && matches!(name.as_str(), "atan2" | "arctan2") && *self.peek() == Tok::LParen && !self.names.contains(&name) {
            let from = self.i;
            self.next();
            let args = self.args_until(Tok::RParen, "閉じ括弧 ')'")?;
            if let Some(e) = crate::textbook::principal::two_argument(&name, &args) {
                return Ok(e);
            }
            self.i = from;
        }
        // D^{1/2}f・D_qf・Ea_n・f^Δ(t)・σ(t)（文書 41 の CG4）
        if primes == 0 {
            if let Some(e) = self.discrete_after(&name)? {
                return Ok(e);
            }
        }
        // σ_min(M)・ρ(M)・pinv A（文書 30 の DF4）
        if primes == 0 && !self.names.contains(&name) {
            if let Some(e) = self.matrix_value(&name)? {
                return Ok(e);
            }
        }
        // 分割・測度の書き方 R(f, Δ, ζ)・μ([0, 1])・f_*μ（文書 28）
        if primes == 0 && (!self.names.contains(&name) || self.pushes_forward()) {
            if let Some(e) = self.notation_after(&name)? {
                return Ok(e);
            }
            // 集合を取る名前 length(A)・area(A)・outercontent(A)（数の引数なら、今までどおり決めていない名前）
            if self.takes_set(&name) && (self.set_like(self.i) || self.image_like(self.i)) {
                if let Some(e) = self.notation_op(&name)? {
                    return Ok(e);
                }
            }
        }
        // 添字つきの命令 `{Inf}_(x)(f)`・`{Inf}_1(f)`・`{Stab_rho}(f)`（文書 32。名前の表は views::SUBSCRIPTED）: 引数の頭に添字を入れる
        if primes == 0 && !self.names.contains(&name) {
            if let Some(e) = self.subscripted_command(&name)? {
                return Ok(e);
            }
        }
        // 分野ごとの見方の命令 `{fit}(P, ax+b)`（latex.ts は知らない \operatorname{fit} を {fit} にする。文書 25）。
        // 利用者が同じ名前の関数を定義していれば、上の呼び出しが先に勝つ。同じ名前のスライダーは views::call が積に戻す
        if primes == 0 && *self.peek() == Tok::LParen && crate::views::named(&name) {
            self.next();
            // 分布の相手の集合を直に書く median({a_n ∣ 1 ≤ n ≤ 20})（文書 30 の DF1）
            let mut args = Vec::new();
            if crate::views::spread::takes_set(&name) && *self.peek() == Tok::Sym('⦃') {
                args.push(Expr::Cond(Box::new(Formula::Set(self.set_expr()?))));
                if *self.peek() == Tok::RParen {
                    self.next();
                    return Ok(Expr::Op { op: name, args });
                }
                self.expect(Tok::Comma, "','")?;
            }
            args.extend(self.args_until(Tok::RParen, "閉じ括弧 ')'")?);
            return self.applied(Expr::Op { op: name, args });
        }
        if primes > 0 {
            return Ok(Expr::Prime { name, order: primes });
        }
        if *self.peek() == Tok::Sub {
            self.next();
            self.expect(Tok::LParen, "'('")?;
            // 添字が 2 つなら組（行列の成分 A_(1, 2)）
            let mut ix = self.args_until(Tok::RParen, "閉じ括弧 ')'")?;
            let index = if ix.len() == 1 { ix.remove(0) } else { Expr::Tuple(ix) };
            // 番号つきの関数・格子 F_(n)(x)・a_(n)(i, j)（文書 25）: 機能が引き受けた名前だけ
            if let Some(call) = self.indexed_call(&name, &index)? {
                return Ok(call);
            }
            // 曲面 S(u, v) の、引数の名前での偏微分に点を入れた S_u(a, b)（文書 28 の RL9。前は誤り）
            if let Expr::Var(v) = &index {
                if *self.peek() == Tok::LParen && self.names.contains(&format!("{name}{PARTIAL}{v}")) {
                    self.next();
                    let mut args = vec![Expr::Var(name), index];
                    args.extend(self.args_until(Tok::RParen, "閉じ括弧 ')'")?);
                    return Ok(Expr::Op { op: INDEXED.into(), args });
                }
            }
            // ヤコビ行列 J_F(u, v)・J_F（F は定義した名前。関数でなければ、展開の段でベッセル関数・文字に戻す。文書 30 の DF14）
            if let ("J", false, Expr::Var(f)) = (name.as_str(), self.names.iter().any(|n| n == "J"), &index) {
                if self.names.contains(f) {
                    return self.jacobian(f.clone());
                }
            }
            // ヘッセ行列 H_f(a, b)・H_f（H を決めた行があれば、その定義。文書 42 の ST10）
            if let ("H", false, Expr::Var(f)) = (name.as_str(), self.names.iter().any(|n| n == "H"), &index) {
                if self.names.contains(f) {
                    return self.derivative_matrix("hessian", f.clone());
                }
            }
            // 添字の付いた特殊関数 J_(nu)(x)・C_(n)^(r)（RD2。組の添字は行列の成分のまま）
            if !matches!(index, Expr::Tuple(_)) {
                if let Some(call) = self.special_sub_call(&name, Some(index.clone())) {
                    return Ok(call);
                }
                if let Some(call) = self.arithmetic_call(&name, Some(index.clone())) {
                    return Ok(call);
                }
            }
            // 偏微分の略記に点を入れた f_x(a, b)・f_{xy}(a_n, b_n)（f は定義した名前）: 点での値 @at(f_x, x, a, y, b)（#381。
            // 前は f_x と組 (a, b) の掛け算に読んだ）
            if self.names.contains(&name) && *self.peek() == Tok::LParen && crate::expand::partial_subscript(&index).is_some() {
                let start = self.i;
                self.next();
                let point = self.args_until(Tok::RParen, "閉じ括弧 ')'")?;
                if (2..=3).contains(&point.len()) {
                    let mut args = vec![Expr::Index { name, index: Box::new(index) }];
                    for (v, a) in ["x", "y", "z"].iter().zip(point) {
                        args.extend([Expr::Var((*v).into()), a]);
                    }
                    return Ok(Expr::Op { op: "at".into(), args });
                }
                self.i = start;
            }
            return Ok(Expr::Index { name, index: Box::new(index) });
        }
        // 数字の添字の付いた大文字 1 字 T7（字句が T_7 を 1 つの名前にした）の後ろの括弧（RD2）。
        // C_1^2・A_1^2 は定数 C₁ の 2 乗のことが多いので、組合せ・順列は文字の添字 C_n^r だけ
        let mut chars = name.chars();
        if let (Some(head), digits) = (chars.next(), chars.as_str()) {
            // 番号が数の F_5(x)・a_5(2, 3) も（字句は F5・a5 の 1 つの名前にする）
            if !digits.is_empty() && digits.len() < 15 && digits.bytes().all(|b| b.is_ascii_digit()) {
                if let Some(call) = self.indexed_call(&head.to_string(), &Expr::Num(digits.parse::<u64>().unwrap_or(0) as f64))? {
                    return Ok(call);
                }
            }
            // He_3(x)（字句は He3 の 1 つの名前）
            if let Some(d) = name.strip_prefix("He").filter(|d| !d.is_empty() && d.len() < 4 && d.bytes().all(|b| b.is_ascii_digit())) {
                if let Some(call) = self.special_sub_call("He", Some(Expr::Num(d.parse::<u64>().unwrap_or(0) as f64))) {
                    return Ok(call);
                }
            }
            if head.is_ascii_uppercase() && head != 'C' && head != 'A' && !digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit()) && digits.len() < 15 {
                if let Some(call) = self.special_sub_call(&head.to_string(), Some(Expr::Num(digits.parse::<u64>().unwrap_or(0) as f64))) {
                    return Ok(call);
                }
            }
        }
        // 1 つの名前になった {J_F}（\det J_F）
        if let Some(f) = name.strip_prefix("J_").filter(|f| self.names.iter().any(|n| n == f)) {
            return self.jacobian(f.to_string());
        }
        if let Some(f) = name.strip_prefix("H_").filter(|f| !self.names.iter().any(|n| *n == name) && self.names.iter().any(|n| n == f)) {
            return self.derivative_matrix("hessian", f.to_string());
        }
        // 数論の関数 φ(n)・μ(n)・d(n)・σ_2(n)（文書 36 の RG3）
        if let Some(call) = self.arithmetic_call(&name, None) {
            return Ok(call);
        }
        if let Some(k) = name.strip_prefix("sigma").and_then(|k| k.parse::<u32>().ok()) {
            if let Some(call) = self.arithmetic_call("sigma", Some(Expr::Num(f64::from(k)))) {
                return Ok(call);
            }
        }
        // 1 文字の名前の特殊関数 W(x)・η(x)（D2）
        if name == "W" || name == "eta" {
            if let Some(call) = self.special_sub_call(&name, None) {
                return Ok(call);
            }
        }
        Ok(Expr::Var(name))
    }

    /// ヤコビ行列 $J_F$ の後: 点の括弧があれば読む
    fn jacobian(&mut self, f: String) -> Result<Expr, ParseError> {
        self.derivative_matrix("jacobian", f)
    }

    /// `J_F`・`H_f` の命令
    fn derivative_matrix(&mut self, op: &str, f: String) -> Result<Expr, ParseError> {
        let mut args = vec![Expr::Var(f)];
        if *self.peek() == Tok::LParen {
            self.next();
            args.extend(self.args_until(Tok::RParen, "閉じ括弧 ')'")?);
        }
        Ok(Expr::Op { op: op.into(), args })
    }

    /// 読んだばかりの名前が、行列 `⟦…⟧` の升の全部で、ほかの升に単位行列・零行列の名前（I・O・I_2）があるか
    fn block_cell(&self) -> bool {
        let tok = |k: usize| self.toks.get(k).map(|t| &t.tok);
        let Some(me) = self.i.checked_sub(1) else { return false };
        if !matches!(me.checked_sub(1).and_then(tok), Some(Tok::LMat | Tok::Comma | Tok::Semi)) {
            return false;
        }
        let mut depth = 0i32;
        let open = (0..me).rev().find(|k| {
            match tok(*k) {
                Some(Tok::RMat | Tok::RParen | Tok::RBracket) => depth += 1,
                Some(Tok::LMat | Tok::LParen | Tok::LBracket) => depth -= 1,
                _ => {}
            }
            depth < 0
        });
        let Some(open) = open.filter(|k| tok(*k) == Some(&Tok::LMat)) else { return false };
        let end = self.matching_close(open).unwrap_or(self.toks.len());
        let unit = |v: &str| matches!(v, "I" | "E" | "O") && crate::views::matrix_words::free(v) || crate::views::matrix_words::sized(v).is_some();
        (open + 1..end).any(|k| k != me && matches!(tok(k), Some(Tok::Var(v)) if unit(v)))
    }

    /// 行列の値になる名前 $\sigma_{\min}(M)$・$\sigma_{\max}(M)$・$\rho(M)$（文書 30 の DF4）。括弧が無ければ直後の 1 つに掛かる（`det A` と同じ）。
    /// $\rho$ は、括弧の中に行列（行列の字句か、定義した値の名前）があるときだけ。行列でなければ、展開の段で ρ との積に戻す
    fn matrix_value(&mut self, name: &str) -> Result<Option<Expr>, ParseError> {
        let at = |k: usize| self.toks.get(self.i + k).map(|t| &t.tok);
        let op = match (name, at(0), at(1), at(2), at(3)) {
            ("sigma", Some(Tok::Sub), Some(Tok::LParen), Some(Tok::Func(Func::Min)), Some(Tok::RParen)) => "sigmamin",
            ("sigma", Some(Tok::Sub), Some(Tok::LParen), Some(Tok::Func(Func::Max)), Some(Tok::RParen)) => "sigmamax",
            ("pinv" | "cond" | "chol" | "inertia" | "qr" | "svd", Some(Tok::Var(_) | Tok::LMat), ..) => name,
            // 余因子行列 adj A（文書 35 の DT2）
            ("adj" | "vec", Some(Tok::Var(_) | Tok::LMat), ..) => name,
            // 単位行列 I_2・E_3、零行列 O_2（決めていない名前だけ。行・節の頭の I_2=… は名前。I_2(x) は変形ベッセル関数のまま）
            (_, next, ..) if next != Some(&Tok::LParen) && next != Some(&Tok::Sub) && !(next == Some(&Tok::Rel(Rel::Eq)) && (self.i == 1 || self.toks.get(self.i.wrapping_sub(2)).is_some_and(|t| t.tok == Tok::Comma))) && crate::views::matrix_words::sized(name).is_some() => {
                return Ok(crate::views::matrix_words::sized(name));
            }
            // ブロック行列の升の I_1（1×1）。ほかの所の I_1 は、今までどおり文字
            ("I1" | "E1" | "O1", Some(Tok::Comma | Tok::Semi | Tok::RMat), ..) if self.block_cell() && crate::views::matrix_words::free(name) && !crate::views::matrix_words::given(name) => {
                let v = if name == "O1" { 0.0 } else { 1.0 };
                return Ok(Some(Expr::Matrix { rows: 1, cols: 1, items: vec![Expr::Num(v)] }));
            }
            ("rref" | "echelon" | "linv" | "rinv", Some(Tok::Var(_) | Tok::LMat | Tok::LBracket), ..) => name,
            ("rho", Some(Tok::LParen), ..) => {
                let mut depth = 0;
                let inside = self.toks[self.i..].iter().take_while(|t| {
                    depth += i32::from(t.tok == Tok::LParen) - i32::from(t.tok == Tok::RParen);
                    depth > 0
                });
                if !inside.into_iter().any(|t| matches!(&t.tok, Tok::LMat) || matches!(&t.tok, Tok::Var(v) if self.names.contains(v) && crate::expand::may_be_factor(v))) {
                    return Ok(None);
                }
                let arg = self.primary()?;
                let factor = self.postfixes(arg.clone(), true)?;
                return Ok(Some(Expr::Op { op: "specrad".into(), args: vec![arg, factor] }));
            }
            _ => return Ok(None),
        };
        if name == "sigma" {
            self.i += 4;
        }
        let args = if *self.peek() == Tok::LParen {
            self.next();
            self.args_until(Tok::RParen, "閉じ括弧 ')'")?
        } else {
            vec![self.power()?]
        };
        Ok(Some(Expr::Op { op: op.into(), args }))
    }

    /// 添字つきの命令の後: 添字と引数を読んで `Op{命令, [添字, 引数…]}` にする。添字の後ろに括弧が無ければ、何も読まずに None
    fn subscripted_command(&mut self, name: &str) -> Result<Option<Expr>, ParseError> {
        let Some((op, sub)) = crate::views::subscripted(name) else { return Ok(None) };
        let start = self.i;
        let index = match sub {
            Some(sub) => sub.parse::<u32>().map_or_else(|_| Expr::Var(sub.into()), |k| Expr::Num(f64::from(k))),
            None => {
                if *self.peek() != Tok::Sub || self.toks.get(self.i + 1).map(|t| &t.tok) != Some(&Tok::LParen) {
                    return Ok(None);
                }
                self.next();
                self.next();
                let mut ix = self.args_until(Tok::RParen, "閉じ括弧 ')'")?;
                if ix.len() == 1 { ix.remove(0) } else { Expr::Tuple(ix) }
            }
        };
        if *self.peek() != Tok::LParen {
            self.i = start;
            return Ok(None);
        }
        self.next();
        // 極分解 polar_Q(A)。添字の無い polar(A) は極集合（文書 30 の DF10）
        let op = if op == "polar" { "polardec" } else { op };
        // 直交化・分解の添字は、1 つ目のベクトルと紛れないように包む（文書 37 の LN6）
        let index = if crate::views::decompose::values::Op::of(op).is_some() { Expr::Op { op: crate::views::decompose::values::SUBSCRIPT.into(), args: vec![index] } } else { index };
        let mut args = vec![index];
        args.extend(self.args_until(Tok::RParen, "閉じ括弧 ')'")?);
        Ok(Some(Expr::Op { op: op.into(), args }))
    }

    /// 関数を返す命令の後ろの引数 `{walsh}(f)(0,0,1)^(2)`（文書 32 の BA4）: 累乗は、当てはめた値に掛かる
    fn applied(&mut self, f: Expr) -> Result<Expr, ParseError> {
        if *self.peek() != Tok::LParen || !matches!(&f, Expr::Op { op, .. } if crate::views::walsh::FUNCTIONS.contains(&op.as_str())) {
            return Ok(f);
        }
        self.next();
        let mut args = self.args_until(Tok::RParen, "閉じ括弧 ')'")?;
        let arg = if args.len() == 1 { args.remove(0) } else { Expr::Tuple(args) };
        Ok(Expr::Bin(BinOp::Mul, Box::new(f), Box::new(arg)))
    }

    /// 番号つきの関数の呼び出し `F_(n)(x)`・`a_(5)(2, 3)`（文書 25）。機能が「番号と引数を取る」と引き受けた名前
    /// （定義の名前の並びに印 `F_` がある。[`crate::views::Claims::parser_names`]）の後ろに括弧があるときだけ読む
    fn indexed_call(&mut self, name: &str, index: &Expr) -> Result<Option<Expr>, ParseError> {
        if *self.peek() != Tok::LParen || !self.names.iter().any(|n| n.strip_suffix('_') == Some(name)) {
            return Ok(None);
        }
        self.next();
        let mut args = vec![Expr::Var(name.into()), index.clone()];
        args.extend(self.args_until(Tok::RParen, "閉じ括弧 ')'")?);
        Ok(Some(Expr::Op { op: INDEXED.into(), args }))
    }

    /// 特殊関数と読めるかもしれない呼び出し（[`SUBCALL`]。RD2・D1・D2）。名前と添字を読んだ後の、上付き `^(m)` と括弧の引数を読む。
    /// [`SPECIAL_SUBS`] に形（添字・上付きの有無・引数の数）の合う行が無ければ、何も読まずに None（今までどおりの掛け算・累乗）
    fn special_sub_call(&mut self, name: &str, sub: Option<Expr>) -> Option<Expr> {
        if !SPECIAL_SUBS.iter().any(|s| s.0 == name && s.1 == sub.is_some()) {
            return None;
        }
        let start = self.i;
        let found = (|| {
            let mut sup = None;
            if *self.peek() == Tok::Caret && SPECIAL_SUBS.iter().any(|s| s.0 == name && s.1 == sub.is_some()) {
                self.next();
                sup = Some(self.unary().ok()?);
            }
            let args = if *self.peek() == Tok::LParen {
                self.next();
                self.args_until(Tok::RParen, "閉じ括弧 ')'").ok()?
            } else {
                Vec::new()
            };
            // $J_0^2(x)$ は $(J_0(x))^2$（展開の段が決める）
            let power = matches!(sup, Some(Expr::Num(k)) if k >= 2.0 && k.fract() == 0.0);
            special_sub(name, sub.is_some(), sup.is_some(), args.len()).or_else(|| special_sub(name, sub.is_some(), false, args.len()).filter(|_| power))?;
            Some(SubCall::expr(name, sub.clone(), sup, args))
        })();
        if found.is_none() {
            self.i = start;
        }
        found
    }

    /// 字句 `at` が Σ・Π の始まり（`@sumset(d; …) 項`）なら、その添字の文字の届く所（中身は直後の項なので、同じ深さの +・−・関係・区切りまで）
    fn sum_scope(&self, at: usize) -> Option<std::ops::Range<usize>> {
        let tok = |k: usize| self.toks.get(k).map(|t| &t.tok);
        let Some(Tok::Op(op)) = tok(at) else { return None };
        if !matches!(op.as_str(), "sumset" | "prodset" | "sum" | "prod") || tok(at + 1) != Some(&Tok::LParen) {
            return None;
        }
        let mut depth = 0;
        let mut head = true;
        for k in at + 1..self.toks.len() {
            match tok(k)? {
                Tok::LParen | Tok::Sub | Tok::LBracket | Tok::LMat | Tok::Sym('⦃') => depth += 1,
                Tok::RParen | Tok::RBracket | Tok::RMat | Tok::Sym('⦄') => {
                    depth -= 1;
                    if depth < 0 {
                        return Some(at..k);
                    }
                    if depth == 0 && head {
                        head = false;
                        // 項の頭の符号は、区切りでない
                        if matches!(tok(k + 1), Some(Tok::Plus | Tok::Minus)) {
                            return Some(at..self.toks.len());
                        }
                    }
                }
                Tok::Rel(_) | Tok::Plus | Tok::Minus | Tok::Comma | Tok::Semi | Tok::Sym(_) | Tok::Eof if depth == 0 => return Some(at..k),
                _ => {}
            }
        }
        Some(at..self.toks.len())
    }

    /// 数論の関数と読めるかもしれない呼び出し $\varphi(n)$・$\sigma_k(n)$（文書 36 の RG3）: 引数が整数の式の形
    /// （[`crate::arith::integer_shape`]）のときだけ [`SUBCALL`] の節にする。読むかどうかは、同じ名前の行・スライダーを見て展開の段が決める。
    /// 行の中に、同じ名前が括弧の無い形でもあれば（$\{d\mid\exists k,\ 12=d(2k+1)\}$ の d・$\rho=\varphi(2)\cos\varphi$ の φ）、それは数の文字なので、
    /// 今までどおりの掛け算。ただし Σ・Π の添字の文字は、その Σ・Π の中だけ（$\sum_{d\mid n}1=d(n)$ の右辺は約数の個数）。角 θ・ρ のある行の φ も掛け算
    fn arithmetic_call(&mut self, name: &str, sub: Option<Expr>) -> Option<Expr> {
        if *self.peek() != Tok::LParen || crate::arith::letter(name, sub.is_some()).is_none() {
            return None;
        }
        let letter = |k: usize| match &self.toks[k].tok {
            Tok::Var(v) if v == "theta" || v == "rho" => name == "phi",
            Tok::Var(v) if v == name && !matches!(self.toks.get(k + 1).map(|t| &t.tok), Some(Tok::LParen | Tok::Sub)) => {
                let holds = |r: &std::ops::Range<usize>, at: usize| r.contains(&at);
                let sums: Vec<_> = (0..k).filter_map(|s| self.sum_scope(s)).filter(|r| holds(r, k)).collect();
                sums.is_empty() || sums.iter().any(|r| holds(r, self.i))
            }
            _ => false,
        };
        if (0..self.toks.len()).any(letter) {
            return None;
        }
        let start = self.i;
        self.next();
        let args = self.args_until(Tok::RParen, "閉じ括弧 ')'").ok();
        match args {
            Some(args) if matches!(args.as_slice(), [a] if crate::arith::integer_shape(name, a)) => Some(SubCall::expr(name, sub, None, args)),
            _ => {
                self.i = start;
                None
            }
        }
    }

    /// `,` で区切った式を、`close` まで読む（`close` も読み進める）
    fn args_until(&mut self, close: Tok, what: &str) -> Result<Vec<Expr>, ParseError> {
        let mut args = vec![self.expr()?];
        while *self.peek() == Tok::Comma {
            self.next();
            args.push(self.expr()?);
        }
        self.expect(close, what)?;
        Ok(args)
    }

    /// 関係の連鎖 `a ≤ b < c` を 1 つ読む（`Expr::Op { op: "rel:≤<", args: [a, b, c] }`。関係が無ければ誤り）
    fn relation_chain(&mut self, what: &str) -> Result<Expr, ParseError> {
        let first = self.expr()?;
        self.relation_chain_from(first, what)
    }

    /// 軌跡の引数 1 つ: 式か、範囲の関係の連鎖（`0 < t < π`・`t ≥ 0`）か、`t ∈ ℝ`（`-∞ < t < ∞` と同じ）
    fn locus_arg(&mut self) -> Result<Expr, ParseError> {
        let first = self.expr()?;
        match self.peek() {
            Tok::Rel(_) => self.relation_chain_from(first, "軌跡の範囲"),
            Tok::Sym('∈') => {
                self.next();
                if self.sym() != Some('ℝ') {
                    return err("軌跡の範囲は t ∈ ℝ か、0 < t < π のように書いてください", self.pos());
                }
                self.next();
                let inf = Expr::Num(f64::INFINITY);
                Ok(Expr::Op { op: "rel:<<".into(), args: vec![Expr::Neg(Box::new(inf.clone())), first, inf] })
            }
            _ => Ok(first),
        }
    }

    /// 1 つ目の式 `first` を読んだ後の、関係の連鎖の残り
    fn relation_chain_from(&mut self, first: Expr, what: &str) -> Result<Expr, ParseError> {
        let mut exprs = vec![first];
        let mut rels = String::new();
        while let Tok::Rel(r) = *self.peek() {
            self.next();
            rels.push(match r {
                Rel::Eq => '=',
                Rel::Lt => '<',
                Rel::Le => '≤',
                Rel::Gt => '>',
                Rel::Ge => '≥',
            });
            exprs.push(self.expr()?);
        }
        if rels.is_empty() {
            return err(format!("{what}には、0 ≤ x ≤ 1 のように ≤・< などを書いてください"), self.pos());
        }
        Ok(Expr::Op { op: format!("rel:{rels}"), args: exprs })
    }

    /// 添字と条件 `(n; 条件)`（`@名前` は読んだ後）。3 つ目は、添字に i があるか（中身の i も、虚数単位でなく添字にする）。
    ///
    /// - 添字の i（`@sumset(i; 1 ≤ i ≤ 4) i`）は、字句では虚数単位なので変数にする（Binder の Σ_{i=1}^{n} と同じ。#163）
    /// - 連鎖の内側の名前は全部添字（`@sumset(i; 1 ≤ i < j ≤ n)` は (i, j) の和。両端の名前はパラメータ。2026-12-08 に利用者が決めた Q4）
    fn index_set(&mut self, name: &str) -> Result<(Expr, Formula, bool), ParseError> {
        self.expect(Tok::LParen, &format!("@{name} の後の '('"))?;
        let vars = self.expr()?;
        self.expect(Tok::Semi, "';'")?;
        let cond = positive_divisors(&self.formula()?);
        self.expect(Tok::RParen, "閉じ括弧 ')'")?;
        let vars = chain_inner_indices(vars, &cond);
        let as_var = |e: &Expr| if matches!(e, Expr::Const(Constant::I)) { Expr::Var("i".into()) } else { e.clone() };
        let imaginary = match &vars {
            Expr::Tuple(items) => items.iter().any(|e| matches!(e, Expr::Const(Constant::I))),
            e => matches!(e, Expr::Const(Constant::I)),
        };
        if !imaginary {
            return Ok((vars, cond, false));
        }
        let vars = match &vars {
            Expr::Tuple(items) => Expr::Tuple(items.iter().map(as_var).collect()),
            e => as_var(e),
        };
        Ok((vars, cond.rewrite_exprs(&imaginary_to_index), true))
    }

    /// 部分集合を動く和・積の頭 `(J; J ⊆ S)`・`(J; ∅ ≠ J ⊆ S)`・`(J; J ⊆ S, J ≠ ∅)`・`(J; J ⊊ S)`（`@sumset` は読んだ後。文書 21 の RD14）。
    /// 括弧の中の深さ 1 に包含の記号が無ければ、何も読まずに None（ふつうの集合の上の和）。
    /// `Expr::Op { op: SUBSET_SUM か SUBSET_PRODUCT, args: [Var(J), Cond(Set(S)), 印（1: 空集合を除く、2: S を除く）, 中身] }`
    fn subset_index(&mut self, name: &str) -> Result<Option<Expr>, ParseError> {
        if *self.peek() != Tok::LParen {
            return Ok(None);
        }
        let Some(close) = self.matching_close(self.i) else { return Ok(None) };
        let mut depth = 0;
        let has_subset = self.toks[self.i..close].iter().any(|t| {
            match t.tok {
                Tok::LParen | Tok::LBracket | Tok::LMat => depth += 1,
                Tok::RParen | Tok::RBracket | Tok::RMat => depth -= 1,
                _ => {}
            }
            depth == 1 && matches!(t.tok, Tok::Sym(c) if SUBSET_CHARS.contains(c))
        });
        if !has_subset {
            return Ok(None);
        }
        let pos = self.pos();
        let usage = || err::<Option<Expr>>("部分集合を動く和は、Σ_{J ⊆ S} か Σ_{∅ ≠ J ⊆ S} の形で書いてください（S は要素を並べた集合か、その名前）", pos);
        self.next();
        let Tok::Var(var) = self.next().tok else { return usage() };
        if *self.peek() != Tok::Semi {
            return usage();
        }
        self.next();
        let (mut set, mut nonempty, mut proper) = (None, false, false);
        loop {
            if self.sym() == Some('∅') {
                self.next();
                if self.sym() != Some('≠') {
                    return usage();
                }
                self.next();
                nonempty = true;
            }
            if !matches!(&self.next().tok, Tok::Var(v) if *v == var) {
                return usage();
            }
            match self.sym() {
                Some('≠') => {
                    self.next();
                    if self.sym() != Some('∅') {
                        return usage();
                    }
                    self.next();
                    nonempty = true;
                }
                Some(c @ ('⊆' | '⊂' | '⊊')) if set.is_none() => {
                    self.next();
                    set = Some(self.set_expr()?);
                    proper = c == '⊊';
                }
                _ => return usage(),
            }
            if *self.peek() != Tok::Comma {
                break;
            }
            self.next();
        }
        self.expect(Tok::RParen, "閉じ括弧 ')'")?;
        let Some(set) = set else { return usage() };
        let body = self.term()?;
        let op = if name == "sumset" { SUBSET_SUM } else { SUBSET_PRODUCT };
        Ok(Some(Expr::Op { op: op.into(), args: vec![Expr::Var(var), Expr::Cond(Box::new(Formula::Set(set))), Expr::Num(f64::from(u8::from(nonempty) + 2 * u8::from(proper))), body] }))
    }

    /// 領域の上の積分 `@intset((x, y), 条件, 条件, …)(中身)`（`@intset(` は読んだ後）。中身は直後の項。
    /// `Expr::Op { op: "intset", args: [変数の組, 関係の連鎖…, 中身] }`
    fn intset(&mut self) -> Result<Expr, ParseError> {
        let mut args = self.region_args()?;
        // `; {vec}`: ベクトル場と向きの付いた要素の内積（F · dr、F · dS）。`; {d_s}`・`; {d_x}, {d_y}` は積分の記号の d の後の文字
        // （弧長 ds・面積 dS・dA・体積 dV・座標 dx。範囲の次元と合っているかを確かめる）。`,` で区切って並べられる
        if *self.peek() == Tok::Semi {
            self.next();
            loop {
                match self.next().tok {
                    // d\mu で書いた面積の印: 測度 μ を決めた行があるときだけ残す（文書 28 の 2.7）
                    Tok::Var(m) if m.strip_prefix("by_").is_some_and(|n| !self.names.iter().any(|x| x.strip_suffix(MEASURE) == Some(n))) => {}
                    Tok::Var(m) => args.push(Expr::Op { op: format!("mode:{m}"), args: Vec::new() }),
                    _ => return err("; の後には {vec} か {d_s} のように書いてください", self.pos()),
                }
                if *self.peek() != Tok::Comma {
                    break;
                }
                self.next();
            }
        }
        self.expect(Tok::RParen, "閉じ括弧 ')'")?;
        args.push(self.term()?);
        crate::contour::lettered(&mut args);
        Ok(Expr::Op { op: "intset".into(), args })
    }

    /// 箱の上の積分 `@boxint(x;a;b;n)(中身)`: 変数 1 つの束縛の節 [a, b, n]（n が文字なら、その名前も 4 つ目に）。中身の `x_1` は、成分 `x_(1)` に
    fn box_integral(&mut self) -> Result<Expr, ParseError> {
        self.expect(Tok::LParen, "@boxint の後の '('")?;
        let pos = self.pos();
        let Tok::Var(var) = self.next().tok else { return err("箱の上の積分の変数は、x のような 1 つの文字にしてください", pos) };
        let mut args = Vec::new();
        for _ in 0..3 {
            self.expect(Tok::Semi, "@boxint(変数;下の端;上の端;次元) の ';'")?;
            args.push(self.expr()?);
        }
        self.expect(Tok::RParen, "閉じ括弧 ')'")?;
        if let Some(Expr::Var(n)) = args.last() {
            args.push(Expr::Text(n.clone()));
        }
        let body = self.term()?.rewrite(&|e| match e {
            Expr::Var(v) => {
                let k = v.strip_prefix(var.as_str())?.parse::<u32>().ok()?;
                Some(Expr::Index { name: var.clone(), index: Box::new(Expr::Num(f64::from(k))) })
            }
            _ => None,
        });
        Ok(Expr::Binder { op: crate::expand::boxes::BOX.into(), var, args, body: Box::new(body) })
    }

    /// 回転数 `@ind(経路; a)`（`@ind(` は読んだ後。文書 6 の Z3）。経路は `@intset` の範囲と同じ書き方（`(z), abs(z) = 1`・
    /// `[0, 1, i, 0]`・`{gamma}`・`e^(it), 0 ≤ t ≤ 2π`）。`Expr::Op { op: "ind", args: [点, 条件…, a] }`
    fn winding_number(&mut self) -> Result<Expr, ParseError> {
        let mut args = self.region_args()?;
        self.expect(Tok::Semi, "回転数の点の前の ';'（@ind(経路; a)）")?;
        args.push(self.expr()?);
        self.expect(Tok::RParen, "閉じ括弧 ')'")?;
        Ok(Expr::Op { op: "ind".into(), args })
    }

    /// `@intset(` の範囲の部分: 変数の組（か点・経路の式）と、`,` で続く条件の並び
    fn region_args(&mut self) -> Result<Vec<Expr>, ParseError> {
        let vars = self.expr()?;
        let mut args = vec![vars];
        // 条件の並び。式だけのもの（`x, y ∈ [0, 1]` の `x`・`|x|, |y| ≤ 1` の `|x|`）があれば、まとめて書いた略記として分ける
        let mut parts: Vec<CondPart> = Vec::new();
        let ends = |p: &Self| matches!(p.peek(), Tok::Comma | Tok::Semi | Tok::RParen);
        while *self.peek() == Tok::Comma {
            self.next();
            // ふつうは関係の連鎖。「または」「否定」などの論理式（x² + y² ≤ 1 ∨ (x − 1)² + y² ≤ 1・¬(x² + y² < 1)）なら、
            // 読み直して論理式として持つ
            let start = self.i;
            let pos = self.pos();
            match self.relation_chain("積分する領域の条件") {
                Ok(chain) if ends(self) => parts.push(CondPart::F(Formula::Chain(chain_of_rel(chain)))),
                first => {
                    self.i = start;
                    match self.equivalence() {
                        Ok(Formula::Set(SetE::Named(n))) if ends(self) => parts.push(CondPart::Bare { e: Expr::Var(n), pos, err: None }),
                        Ok(f) if ends(self) => parts.push(CondPart::F(f)),
                        // 論理式としても読めなければ、関係の連鎖としての誤りを出す（式だけなら、略記の候補）
                        _ => {
                            self.i = start;
                            let first = match first {
                                Err(e) => e,
                                // 関係の連鎖として読めて、後ろに続きがある: 今までどおり（後で閉じ括弧の誤りになる）
                                Ok(_) => {
                                    let chain = self.relation_chain("積分する領域の条件")?;
                                    parts.push(CondPart::F(Formula::Chain(chain_of_rel(chain))));
                                    break;
                                }
                            };
                            match self.expr() {
                                Ok(e) if ends(self) => parts.push(CondPart::Bare { e, pos, err: Some(first) }),
                                _ => return Err(first),
                            }
                        }
                    }
                }
            }
        }
        let bare = parts.iter().any(|p| matches!(p, CondPart::Bare { .. }));
        let parts = if bare {
            shared_bounds_in_formulas(parts)?
        } else {
            parts.into_iter().filter_map(|p| if let CondPart::F(f) = p { Some(f) } else { None }).collect()
        };
        for f in parts {
            args.push(match f {
                Formula::Chain(c) if !c.rels.is_empty() => rel_of_chain(c),
                f => Expr::Cond(Box::new(f)),
            });
        }
        Ok(args)
    }

    /// 場合分け `@cases(値, 条件, 条件; 値, 条件; それ以外の値)`（`@cases(` は読んだ後）。
    /// 場合ごとに `Expr::Op { op: "case", args: [値, 関係の連鎖, …] }`、関係の連鎖は `Expr::Op { op: "rel:<≤", args: [式, 式, 式] }`
    /// （`rel:` の後に関係を 1 文字ずつ。`=` `<` `≤` `>` `≥`）。関係の連鎖だけでない条件（≠・∈・∨ など）は `Expr::Cond`（#334）
    fn cases(&mut self) -> Result<Expr, ParseError> {
        let mut cases = Vec::new();
        loop {
            let value = self.expr()?;
            let mut args = vec![value];
            while *self.peek() == Tok::Comma {
                self.next();
                let start = self.i;
                let first = self.expr();
                let mut exprs = Vec::new();
                let mut rels = String::new();
                if let Ok(e) = first {
                    exprs.push(e);
                    while let Tok::Rel(r) = *self.peek() {
                        self.next();
                        rels.push(match r {
                            Rel::Eq => '=',
                            Rel::Lt => '<',
                            Rel::Le => '≤',
                            Rel::Gt => '>',
                            Rel::Ge => '≥',
                        });
                        exprs.push(self.expr()?);
                    }
                }
                if !rels.is_empty() && matches!(self.peek(), Tok::Comma | Tok::Semi | Tok::RParen) {
                    let kinds: Vec<Rel> = rels.chars().map(|c| match c { '<' => Rel::Lt, '≤' => Rel::Le, '>' => Rel::Gt, '≥' => Rel::Ge, _ => Rel::Eq }).collect();
                    let exprs = crate::expand::extremum::by_bounds(exprs, &kinds);
                    args.push(Expr::Op { op: format!("rel:{rels}"), args: exprs });
                    continue;
                }
                // 関係の連鎖だけでない条件（≠・∈・∨・∧・¬ を含む）は、行の条件と同じ論理式として読む（#334）
                self.i = start;
                match self.equivalence() {
                    Ok(Formula::Set(_)) | Err(_) if rels.is_empty() => {
                        self.i = start;
                        self.expr()?;
                        return err("場合分けの条件には、x < 0 のように =・<・≠・∈ などを書いてください", self.pos());
                    }
                    Ok(f) => args.push(Expr::Cond(Box::new(f))),
                    Err(e) => return Err(e),
                }
            }
            cases.push(Expr::Op { op: "case".into(), args });
            match self.peek() {
                Tok::Semi => {
                    self.next();
                }
                Tok::RParen => {
                    self.next();
                    return Ok(Expr::Op { op: "cases".into(), args: cases });
                }
                _ => return err("場合分けは、場合を ; で区切り、) で閉じてください", self.pos()),
            }
        }
    }

    /// `@名前` の演算子（[`op_kind`]）
    fn op(&mut self, name: String, pos: usize) -> Result<Expr, ParseError> {
        if name == "cases" {
            self.expect(Tok::LParen, "@cases の後の '('")?;
            return self.cases();
        }
        if name == "intset" {
            self.expect(Tok::LParen, "@intset の後の '('")?;
            return self.intset();
        }
        if name == "ind" {
            self.expect(Tok::LParen, "@ind の後の '('")?;
            return self.winding_number();
        }
        // 差分・q 解析・分数階・時間尺度（文書 41 の CG4。`parser/discrete.rs`）
        if let Some(e) = self.discrete_op(&name, pos)? {
            return Ok(e);
        }
        // 次元が文字の箱の上の積分 `@boxint(x;a;b;n)(中身)`（expand/boxes.rs）
        if name == crate::expand::boxes::BOX {
            return self.box_integral();
        }
        // 分割・測度の書き方（文書 28）
        if let Some(e) = self.notation_op(&name)? {
            return Ok(e);
        }
        // 値としての ∧・∨・⊕・¬（`value_logic` が行の文を書き直して作る。文書 32 の BA1）
        if let Some(f) = crate::value_logic::function(&name) {
            self.expect(Tok::LParen, &format!("@{name} の後の '('"))?;
            let args = self.args_until(Tok::RParen, "閉じ括弧 ')'")?;
            return if f.arities().contains(&args.len()) { Ok(Expr::Call(f, args)) } else { err(format!("@{name} の引数の数が違います"), pos) };
        }
        // 置換の計算（`textbook::permutations` が書き直して作る。文書 35 の DT1）
        if name == crate::permutation::NAME {
            self.expect(Tok::LParen, &format!("@{name} の後の '('"))?;
            let args = self.args_until(Tok::RParen, "閉じ括弧 ')'")?;
            return if args.len() == 4 { Ok(Expr::Call(crate::functions::Func::Perm, args)) } else { err(format!("@{name} の引数の数が違います"), pos) };
        }
        // 条件で決めた整数の値（`implicit_maps::whole` が作る。文書 36 の RG5）
        if name == crate::implicit_maps::whole::NAME {
            self.expect(Tok::LParen, &format!("@{name} の後の '('"))?;
            return Ok(Expr::Call(crate::functions::Func::CondInt, self.args_until(Tok::RParen, "閉じ括弧 ')'")?));
        }
        // 評価の角括弧 [F]_a^b。端点の外側の変数と、中身の変数を区別する。
        if name == "evaldiff" {
            self.expect(Tok::LParen, "@evaldiff の後の '('")?;
            let body = self.expr()?;
            self.expect(Tok::Comma, "','")?;
            let mut args = self.args_until(Tok::RParen, "閉じ括弧 ')'")?;
            let var = match args.len() {
                3 => match args.pop() {
                    Some(Expr::Var(var)) => var,
                    _ => return err("評価の端点で、= の左には変数の名前を書いてください", pos),
                },
                2 => {
                    let mut vars = Vec::new();
                    body.collect_vars(&mut vars);
                    match vars.as_slice() {
                        [] => "x".into(),
                        [var] => var.clone(),
                        _ => {
                            let usual: Vec<_> = vars.iter().filter(|v| matches!(v.as_str(), "x" | "y" | "z" | "t" | "u" | "v" | "r" | "theta" | "phi")).collect();
                            match usual.as_slice() {
                                [var] => (*var).clone(),
                                _ => return err("評価する変数を端点に指定してください（例: [F]_{x=a}^{x=b}）", pos),
                            }
                        }
                    }
                }
                _ => return err("評価の角括弧に下端と上端を付けてください", pos),
            };
            return Ok(Expr::Binder { op: name, var, args, body: Box::new(body) });
        }
        // 底のある対数 `@logbase(b) x` = ln x / ln b（LaTeX の \log_b x。#164）。引数の読み方は ln と同じ
        if name == "logbase" {
            self.expect(Tok::LParen, "@logbase の後の '('")?;
            let base = self.expr()?;
            self.expect(Tok::RParen, "閉じ括弧 ')'")?;
            let ln_x = self.call(crate::functions::Func::Ln, pos)?;
            return Ok(Expr::Bin(BinOp::Div, Box::new(ln_x), Box::new(Expr::Call(crate::functions::Func::Ln, vec![base]))));
        }
        if matches!(name.as_str(), "gauss" | "fracpart" | "mixed" | "falling" | "indicator" | "iverson") {
            self.expect(Tok::LParen, &format!("@{name} の後の '('"))?;
            let args = self.args_until(Tok::RParen, "閉じ括弧 ')'")?;
            // 中身が行列かもしれない (A^3)_{12} は、値を見てから成分か下降階乗に決める（文書 37 の LN1）
            if name == "falling" && args.len() == 2 && crate::views::matrix_language::may_be_matrix(&args[0]) {
                return Ok(Expr::Op { op: name, args });
            }
            return crate::ellipsis::number_notation(&name, args).map_err(|m| ParseError { message: m, pos });
        }
        if name == "qpoch" {
            self.expect(Tok::LParen, "@qpoch の後の '('")?;
            let mut args = self.args_until(Tok::RParen, "閉じ括弧 ')'")?;
            if args.len() != 3 {
                return err("(a;q)_n は、a と q と n の 3 つで書いてください", pos);
            }
            let (n, q, a) = (args.pop().unwrap(), args.pop().unwrap(), args.pop().unwrap());
            return Ok(crate::ellipsis::q_pochhammer(a, q, n));
        }
        if name == "mlim" {
            return self.multi_limit(pos);
        }
        if name == "sumset" || name == "prodset" {
            // 部分集合を動く和・積 `@sumset(J; J ⊆ S)`・`@sumset(J; ∅ ≠ J ⊆ S)`（文書 21 の RD14）
            if let Some(e) = self.subset_index(&name)? {
                return Ok(e);
            }
            // 集合の上の総和・総積 `@sumset(n; 条件) 項`（添字は変数か変数の組）
            let (vars, cond, imaginary) = self.index_set(&name)?;
            let from = self.i;
            let body = self.term()?;
            let mut index = Vec::new();
            vars.collect_vars(&mut index);
            if let Some((own, rest)) = (name == "prodset").then(|| self.next_product(&body, from, &index)).flatten() {
                let own = if imaginary { own.rewrite(&imaginary_to_index) } else { own };
                let head = match (&vars, closed_range(&cond, index.first().map_or("", String::as_str))) {
                    (Expr::Var(v), Some(ends)) => Expr::Binder { op: "prod".into(), var: v.clone(), args: ends.to_vec(), body: Box::new(own) },
                    _ => Expr::Op { op: name, args: vec![vars, Expr::Cond(Box::new(cond)), own] },
                };
                return Ok(Expr::Bin(BinOp::Mul, Box::new(head), Box::new(rest)));
            }
            let body = if imaginary { body.rewrite(&imaginary_to_index) } else { body };
            // a ≤ k ≤ b だけの条件は、上と下に端を書いた @sum(k, a, b) と同じ節（bg1）
            if let Expr::Var(v) = &vars {
                if let Some(ends) = closed_range(&cond, v) {
                    let body = if matches!(v.as_str(), "x" | "y" | "z") { body } else { body.rewrite(&|e| difference_of_index(e, v)) };
                    return Ok(Expr::Binder { op: name.trim_end_matches("set").into(), var: v.clone(), args: ends.to_vec(), body: Box::new(body) });
                }
            }
            return Ok(Expr::Op { op: name, args: vec![vars, Expr::Cond(Box::new(cond)), body] });
        }
        if matches!(name.as_str(), "exists" | "forall" | "unique") {
            // 条件（論理式）の中の ∃・∀ は logic_atom が読む（文書 13 の RL3）。ここに来るのは式の値の位置（y = ∃… など）
            let sym = match name.as_str() { "exists" => "∃", "unique" => "∃!", _ => "∀" };
            return err(format!("{sym}（@{name}(a, 0, 1)）は、条件（等式・不等式・集合の条件）の中に書いてください（式の値としては使えません）"), pos);
        }
        if matches!(name.as_str(), "bigcup" | "bigcap" | "bigvee" | "bigwedge") {
            return err(format!("@{name} は条件・集合の中で使ってください"), pos);
        }
        if name == "class" {
            // q 数 [n]_q（文書 41 の CG4）
            if let Some(e) = self.q_number()? {
                return Ok(e);
            }
            return err(CLASS_AS_VALUE, pos);
        }
        // lb x（ISO の二進対数 log₂ x。文書 21 の RD1・D5）: 引数が数の式なら ln x / ln 2（`@logbase(2) x` と同じ形）。
        // 集合（⦃…⦄・集合の記号・集合の名前）か順序の関係を付けたものなら、今までどおり下界の集合（値にならない）
        if name == "lb" && self.lb_is_number() {
            self.expect(Tok::LParen, "@lb の後の '('")?;
            let x = self.expr()?;
            self.expect(Tok::RParen, "閉じ括弧 ')'")?;
            let ln = |e: Expr| Expr::Call(crate::functions::Func::Ln, vec![e]);
            return Ok(Expr::Bin(BinOp::Div, Box::new(ln(x)), Box::new(ln(Expr::Num(2.0)))));
        }
        // 順序（文書 13 の PO0）: 集合の演算 @ub(S) などは値にならない。@supof(S) などは集合と順序を持つ値の節
        if OrderOp::of(&name).is_some() {
            return err(format!("{}(S) は集合なので、式の値としては使えません（行に {}(S) だけを書くか、x ∈ {}(S)・U = {}(S) の形で使ってください）", name, name, name, name), pos);
        }
        if ORDER_VALUES.contains(&name.as_str()) {
            let (set, rel) = self.order_args(&name)?;
            let mut args = vec![Expr::Cond(Box::new(Formula::Set(set)))];
            args.extend(rel.map(Expr::Text));
            return Ok(Expr::Op { op: name, args });
        }
        // 軌跡 `@locus(M, t, 0 < t < π)`: 範囲は関係の連鎖（端を含まない < も書ける）か `t ∈ ℝ`（文書 6 の L5）
        // 包絡線 `@envelope(y = 2a x − a², a)`: 1 つ目は族の等式（文書 6 の L6）
        // 交点 `@meet(x² + y² = 1, y = t)`: 曲線は等式で書ける（文書 6 の L7）
        if name == "locus" || name == "envelope" || name == "meet" {
            self.expect(Tok::LParen, &format!("@{name} の後の '('"))?;
            let mut args = vec![self.locus_arg()?];
            while *self.peek() == Tok::Comma {
                self.next();
                args.push(self.locus_arg()?);
            }
            self.expect(Tok::RParen, "閉じ括弧 ')'")?;
            return Ok(Expr::Op { op: name, args });
        }
        match op_kind(&name) {
            Some(OpKind::Binder) => {
                self.expect(Tok::LParen, &format!("@{name} の後の '('"))?;
                if crate::expand::extremum::is_name(&name) {
                    if let Some(vars) = self.names_before_condition() {
                        let cond = self.formula()?;
                        return self.extremum_over(&name, &vars, cond);
                    }
                }
                // 添字の i（教科書の Σ_{i=1}^{n}・∫ … di）は、字句では虚数単位なので、ここで変数にする（#163）
                let (var, imaginary) = match self.next().tok {
                    Tok::Var(v) => (v, false),
                    Tok::Const(Constant::I) => ("i".to_string(), true),
                    _ => return err(format!("@{name}( の後には、束縛する変数の名前を書いてください"), pos),
                };
                let args = if self.sym() == Some('∈') && crate::expand::extremum::is_name(&name) {
                    // 範囲を集合で書いた `@min(t∈(0,1)) f`（開いた端・無限の範囲。文書 26 の SN13）
                    self.next();
                    let at = self.pos();
                    let set = self.set_expr()?;
                    let Some(args) = crate::expand::extremum::range_args(set.clone()) else {
                        // 有限集合・整数・名前の集合: 式の集合の上限
                        if *self.peek() != Tok::RParen {
                            return err(format!("{name} の範囲は、[0, 1]・(0, 1]・(0, ∞) のような区間か ℝ で書いてください"), at);
                        }
                        return self.extremum_over(&name, std::slice::from_ref(&var), Formula::In(Expr::Var(var.clone()), set));
                    };
                    self.expect(Tok::RParen, "閉じ括弧 ')'")?;
                    args
                } else if *self.peek() == Tok::Comma {
                    self.next();
                    self.args_until(Tok::RParen, "閉じ括弧 ')'")?
                } else {
                    self.expect(Tok::RParen, "閉じ括弧 ')'")?;
                    Vec::new()
                };
                // 中身は直後の項（掛け算・割り算のかたまり）
                if name == "diff" {
                    self.open_function_name();
                }
                let from = self.i;
                let body = if name == "diff" { self.derivand()? } else { self.term()? };
                let (body, after) = match (name == "prod").then(|| self.next_product(&body, from, std::slice::from_ref(&var))).flatten() {
                    Some((own, rest)) => (own, Some(rest)),
                    None => (body, None),
                };
                // 添字が i なら、中身の i は虚数単位でなく添字（範囲と、この項の外の i は虚数単位のまま）
                let body = if imaginary { body.rewrite(&imaginary_to_index) } else { body };
                // Σ の番号の式の Δf(n) は、ラプラシアンでなく差分 f(n+1) − f(n)
                let body = if matches!(name.as_str(), "sum" | "prod") && !matches!(var.as_str(), "x" | "y" | "z") { body.rewrite(&|e| difference_of_index(e, &var)) } else { body };
                // ∫_a^b f dg（g は定義した関数。文書 28 の 2.5）
                if name == "int" {
                    if let Some(e) = self.stieltjes(&var, &args, &body) {
                        return Ok(e);
                    }
                }
                let node = Expr::Binder { op: name, var, args, body: Box::new(body) };
                if let Some(rest) = after {
                    return Ok(Expr::Bin(BinOp::Mul, Box::new(node), Box::new(rest)));
                }
                Ok(self.derivative(node))
            }
            Some(OpKind::Prefix) => {
                self.open_function_name();
                let body = self.field_operand()?;
                // 番号の式・数列の Δ・∇ は、差分（座標の関数なら、今までどおりラプラシアン・勾配）
                if let Some(e) = self.difference_or_field(&name, &body, pos)? {
                    return Ok(e);
                }
                let node = Expr::Op { op: name, args: vec![body] };
                Ok(self.derivative(node))
            }
            Some(OpKind::Directed) => {
                self.expect(Tok::LParen, &format!("@{name} の後の '('"))?;
                let dir = self.expr()?;
                self.expect(Tok::RParen, "閉じ括弧 ')'")?;
                // 中身は直後の項（d/dx と同じ）
                self.open_function_name();
                let body = self.term()?;
                Ok(self.derivative(Expr::Op { op: name, args: vec![dir, body] }))
            }
            // 行列の演算子は、括弧が無ければ直後の 1 つに掛かる（det A・dim ker A。sin x と同じ読み方）
            Some(OpKind::Func) if matches!(name.as_str(), "det" | "tr" | "ker" | "im" | "dim" | "rank" | "eig" | "diagonalize" | "jordan" | "crit" | "deg") && *self.peek() != Tok::LParen => {
                let start = self.i;
                let mut body = self.power()?;
                // tr AB・det A^{T}B: 間を空けずに並べた大文字は、行列の積
                if matches!(name.as_str(), "det" | "tr" | "rank" | "ker" | "im") {
                    while self.joined_matrix(&body) {
                        body = Expr::Bin(BinOp::Mul, Box::new(body), Box::new(self.power()?));
                    }
                }
                // det A (2 − bᵀA⁻¹b): 行列の名前の後の括弧の中が数なら、det はその前まで（文書 37 の LN9）
                if let ("det" | "rank", Expr::Apply { name: m, primes: 0, args }) = (name.as_str(), &body) {
                    if let ([factor], true) = (args.as_slice(), crate::expand::is_factor_name(m)) {
                        match crate::views::matrix_language::is_number(factor) {
                            Some(true) => {
                                self.i = start + 1;
                                return Ok(Expr::Op { op: name, args: vec![Expr::Var(m.clone())] });
                            }
                            None => return Ok(Expr::Op { op: "detby".into(), args: vec![Expr::Text(name), Expr::Var(m.clone()), factor.clone()] }),
                            Some(false) => {}
                        }
                    }
                }
                if let ("det" | "rank", Expr::Bin(BinOp::Mul, m, factor)) = (name.as_str(), &body) {
                    // det A (t − 1)²
                    if matches!(&**m, Expr::Var(v) if crate::expand::is_factor_name(v)) && self.toks[start + 1..self.i].first().is_some_and(|t| t.tok == Tok::LParen) && crate::views::matrix_language::is_number(factor) == Some(true) {
                        self.i = start + 1;
                        return Ok(Expr::Op { op: name, args: vec![(**m).clone()] });
                    }
                }
                // det 2A・det tA: 数の後に行列が続けば、det(2A)（数 1 つの行列式は書かない）
                if matches!(name.as_str(), "det" | "rank" | "tr") && matches!(body, Expr::Num(_) | Expr::Var(_)) && crate::views::matrix_language::is_number(&body) == Some(true) {
                    let matrix = |t: &Tok| matches!(t, Tok::Var(m) if crate::expand::is_factor_name(m) && crate::views::matrix_language::is_number(&Expr::Var(m.clone())) == Some(false));
                    if matrix(self.peek()) {
                        let mut product = body;
                        while matrix(self.peek()) {
                            product = Expr::Bin(BinOp::Mul, Box::new(product), Box::new(self.power()?));
                        }
                        return Ok(Expr::Op { op: name, args: vec![product] });
                    }
                }
                Ok(Expr::Op { op: name, args: vec![body] })
            }
            Some(OpKind::Func) => {
                self.expect(Tok::LParen, &format!("@{name} の後の '('"))?;
                let mut args = self.args_until(Tok::RParen, "閉じ括弧 ')'")?;
                // ker (A − λI)² は、累乗した行列の核（部分空間の累乗は無い）
                if let ("ker" | "im", [m], Tok::Caret) = (name.as_str(), args.as_slice(), self.peek()) {
                    let m = m.clone();
                    self.next();
                    let paren = *self.peek() == Tok::LParen;
                    if paren {
                        self.next();
                    }
                    let k = if paren { self.expr()? } else { self.power()? };
                    if paren {
                        self.expect(Tok::RParen, "閉じ括弧 ')'")?;
                    }
                    args = vec![Expr::Bin(BinOp::Pow, Box::new(m), Box::new(k))];
                }
                // 列を並べた det(a_1, a_2) は、その列の行列の行列式（文書 35 の DT2）
                if name == "det" && args.len() > 1 {
                    return Ok(Expr::Op { op: name, args: vec![Expr::Matrix { rows: 1, cols: args.len(), items: args }] });
                }
                Ok(Expr::Op { op: name, args })
            }
            None => err(format!("@{name} という演算子はありません"), pos),
        }
    }

    /// 行列の名前（か、その累乗・転置・積）の後ろに、間を空けずに大文字の名前が続くか
    fn joined_matrix(&self, body: &Expr) -> bool {
        let capital = |n: &str| n.len() == 1 && n.starts_with(|c: char| c.is_ascii_uppercase()) && !crate::expand::is_slider(n) && (!crate::expand::is_defined(n) || crate::views::matrix_language::is_number(&Expr::Var(n.into())) != Some(true));
        let mut e = body;
        let ends = loop {
            match e {
                Expr::Var(n) => break capital(n),
                Expr::Bin(BinOp::Pow, a, _) => e = a,
                Expr::Bin(BinOp::Mul, _, b) => e = b,
                _ => break false,
            }
        };
        let close = |t: &Token| match &t.tok {
            Tok::RParen => Some(t.pos + 1),
            Tok::Var(n) if n.len() == 1 => Some(t.pos + 1),
            _ => None,
        };
        ends && matches!(self.peek(), Tok::Var(n) if capital(n)) && self.i > 0 && close(&self.toks[self.i - 1]) == Some(self.toks[self.i].pos)
    }

    /// 多変数の極限 `@mlim((x, y), (a, b)) 中身`（`@mlim` は読んだ後。文書 2 の X0）。左の組は変数の名前 2〜3 個（D8・D15）、
    /// 右の組は近づく先（成分の数は同じ）。中身は直後の項。[`MLIM`] の節で、変数ごとに入れ子にした束縛にする（[`unroll_mlim`]）
    fn multi_limit(&mut self, pos: usize) -> Result<Expr, ParseError> {
        self.expect(Tok::LParen, "@mlim の後の '('")?;
        let left = self.expr()?;
        self.expect(Tok::Comma, "近づく先の前の ','")?;
        let right = self.expr()?;
        // 片側の向き（→ の左が式で、成分が 1 つのときだけ。文書 2 の X5）
        let side = if *self.peek() == Tok::Comma {
            self.next();
            Some(self.expr()?)
        } else {
            None
        };
        self.expect(Tok::RParen, "閉じ括弧 ')'")?;
        let body = self.term()?;
        let one_sided = || err("多変数の極限には、片側の向き（⁺・⁻）は付けられません", pos);
        // ベクトルの名前の変数 `@mlim({vec_x}, 近づく先)`（\lim_{\mathbf x\to\mathbf a}。文書 2 の X6）: 成分の数は展開のときに決める
        // （近づく先が組・ベクトルの名前・0）。変数 1 つの節にしておき、展開（`Expander::vector_variable`）が変数の組の形に読み替える
        if let Expr::Var(v) = &left {
            if v.starts_with("vec_") {
                if side.is_some() {
                    return one_sided();
                }
                if right.uses_var(v) {
                    return err("極限の変数を、近づく先にも使っています", pos);
                }
                return Ok(Expr::Binder { op: MLIM.into(), var: v.clone(), args: vec![right], body: Box::new(body) });
            }
        }
        // → の左が変数の名前の組でなければ、左が式の極限（文書 2 の X5）
        let names_only = matches!(&left, Expr::Tuple(items) if items.iter().all(|i| matches!(i, Expr::Var(_))));
        if !names_only {
            return self.preimage_limit(left, right, side, body, pos);
        }
        if side.is_some() {
            return one_sided();
        }
        let (Expr::Tuple(names), Expr::Tuple(targets)) = (&left, &right) else {
            return err("多変数の極限は (x, y) → (a, b) の形で書いてください", pos);
        };
        let mut vars: Vec<String> = Vec::new();
        for n in names {
            match n {
                Expr::Var(v) if !vars.contains(v) => vars.push(v.clone()),
                Expr::Var(v) => return err(format!("多変数の極限の変数 {v} が 2 回あります"), pos),
                _ => return err("多変数の極限の → の左には、変数の名前の組 (x, y) を書いてください", pos),
            }
        }
        if !(2..=3).contains(&vars.len()) {
            return err("多変数の極限は、変数 2 つか 3 つで書いてください", pos);
        }
        if targets.len() != vars.len() {
            return err(format!("多変数の極限の変数の数（{}）と、近づく先の成分の数（{}）が違います", vars.len(), targets.len()), pos);
        }
        let mut inner = body;
        for v in vars[1..].iter().rev() {
            inner = Expr::Binder { op: MLIM_INNER.into(), var: v.clone(), args: Vec::new(), body: Box::new(inner) };
        }
        Ok(Expr::Binder { op: MLIM.into(), var: vars[0].clone(), args: targets.clone(), body: Box::new(inner) })
    }

    /// → の左が式の極限 `@mlim((2x),(1)) 中身`・`@mlim((x^2),(1),-1) 中身`・`@mlim((x+y,x-y),(2,0)) 中身`（文書 2 の X5。D12・D15）を
    /// [`PLIM`] の節にする。束縛するのは左の式の文字のうち、定義の名前でないもの（出てきた順）。左が変数の名前 1 つなら 1 変数の極限
    fn preimage_limit(&mut self, left: Expr, right: Expr, side: Option<Expr>, body: Expr, pos: usize) -> Result<Expr, ParseError> {
        let side = match side {
            None => 0.0,
            Some(Expr::Num(v)) if v == 1.0 => 1.0,
            Some(s) if s.is_minus_one() => -1.0,
            Some(_) => return err("極限の近づく向きを確かめてください（x → a、x → a⁺、x → a⁻）", pos),
        };
        if let Expr::Var(v) = &left {
            let mut args = vec![right];
            if side != 0.0 {
                args.push(Expr::Num(side));
            }
            return Ok(Expr::Binder { op: "lim".into(), var: v.clone(), args, body: Box::new(body) });
        }
        let lefts = match left {
            Expr::Tuple(items) => items,
            e => vec![e],
        };
        let targets = match right {
            Expr::Tuple(items) => items,
            e => vec![e],
        };
        if lefts.len() > 3 {
            return err("多変数の極限は、変数 2 つか 3 つで書いてください", pos);
        }
        if targets.len() != lefts.len() {
            return err(format!("→ の左の成分の数（{}）と、近づく先の成分の数（{}）が違います", lefts.len(), targets.len()), pos);
        }
        if side != 0.0 && lefts.len() > 1 {
            return err("多変数の極限には、片側の向き（⁺・⁻）は付けられません", pos);
        }
        let mut vars: Vec<String> = Vec::new();
        for l in &lefts {
            l.collect_vars(&mut vars);
        }
        vars.retain(|v| !self.names.contains(v));
        if vars.is_empty() {
            return err("近づける変数が決まりません（→ の左の式に、変数がありません）", pos);
        }
        // 近づく先に極限の変数を使っていないかは、パラメータを外してから展開で調べる
        let mut inner = Expr::Op { op: PLIM_PAIR.into(), args: lefts.into_iter().chain(std::iter::once(body)).collect() };
        for v in vars[1..].iter().rev() {
            inner = Expr::Binder { op: MLIM_INNER.into(), var: v.clone(), args: Vec::new(), body: Box::new(inner) };
        }
        let mut args = targets;
        args.push(Expr::Num(side));
        Ok(Expr::Binder { op: PLIM.into(), var: vars[0].clone(), args, body: Box::new(inner) })
    }

    /// 行列 `⟦a, b; c, d⟧`（`⟦` は読んだ後）
    fn matrix(&mut self, pos: usize) -> Result<Expr, ParseError> {
        let mut rows: Vec<Vec<Expr>> = vec![vec![self.expr()?]];
        loop {
            match self.peek() {
                Tok::Comma => {
                    self.next();
                    let e = self.expr()?;
                    if let Some(row) = rows.last_mut() {
                        row.push(e);
                    }
                }
                Tok::Semi => {
                    self.next();
                    rows.push(vec![self.expr()?]);
                }
                Tok::RMat => {
                    self.next();
                    break;
                }
                _ => return err("行列の成分は , で、行は ; で区切り、⟧ で閉じてください", self.pos()),
            }
        }
        let cols = rows[0].len();
        if rows.iter().any(|r| r.len() != cols) {
            return err("行列の行ごとの成分の数がそろっていません", pos);
        }
        Ok(Expr::Matrix { rows: rows.len(), cols, items: rows.into_iter().flatten().collect() })
    }

    /// 関数呼び出し。`sin(x)`, `sin x`, `sin^2(x)` の3通りを受け付ける。
    /// [`RECIPROCAL_NAMES`] の名前の呼び出し（文書 21 の RD1）。引数・累乗（sech^2 x = (sech x)^2）の読み方は [`Parser::call`] と同じ。
    /// 括弧つきの −1 乗（`sech^((-1))`）は逆関数（arsech）
    fn reciprocal_call(&mut self, f: Func, inner: bool, pos: usize) -> Result<Expr, ParseError> {
        if let Some((-1, len)) = self.paren_order() {
            let inverse = match (f, inner) {
                (Func::Cosh, false) => (Func::Acosh, true),
                (Func::Sinh, false) => (Func::Asinh, true),
                (Func::Tanh, false) => (Func::Atanh, true),
                (Func::Acosh, true) => (Func::Cosh, false),
                (Func::Asinh, true) => (Func::Sinh, false),
                (Func::Atanh, true) => (Func::Tanh, false),
                _ => (f, inner),
            };
            for _ in 0..len {
                self.next();
            }
            return self.reciprocal_call(inverse.0, inverse.1, pos);
        }
        let one = || Box::new(Expr::Num(1.0));
        let wrap = |c: Expr| match c {
            Expr::Call(Func::Ln, mut args) if args.len() == 1 => {
                let zero = Expr::Bin(BinOp::Mul, Box::new(Expr::Num(0.0)), Box::new(Expr::Const(Constant::I)));
                Expr::Call(Func::Ln, vec![Expr::Bin(BinOp::Add, Box::new(args.remove(0)), Box::new(zero))])
            }
            Expr::Call(g, mut args) if inner && args.len() == 1 => {
                let a = args.remove(0);
                Expr::Call(g, vec![Expr::Bin(BinOp::Div, one(), Box::new(a))])
            }
            c => Expr::Bin(BinOp::Div, one(), Box::new(c)),
        };
        Ok(match self.call(f, pos)? {
            Expr::Bin(BinOp::Pow, c, p) => Expr::Bin(BinOp::Pow, Box::new(wrap(*c)), p),
            c => wrap(c),
        })
    }

    /// 括弧の無い引数: 続けて書いた文字・数・π の積の全体（sin xy = sin(xy)・cos bx・sin 2πfx・ln ab）。
    /// 足し引き・関係・`*`・`/`・括弧・分数・次の関数（sin x cos y）・e（cos x e^x）・定義した関数の名前・微分の dx の前で終わる。
    /// 座標などの文字の後ろの i（cos t + sin t i）も、掛ける虚数単位として外に残す。
    /// 積で始まらなければ、何も読まずに None（1 項だけを引数にする）
    fn product_argument(&mut self) -> Option<Expr> {
        let mut product: Option<Expr> = None;
        // 前の因子に文字があるか
        let mut letters = false;
        // 最後の因子が束縛した名前なら（座標の文字か, その後ろに π があるか）。割る数を引数に入れるか（[`Parser::bound_tail`]）
        let mut tail: Option<(bool, bool)> = None;
        loop {
            let (at, dots) = (self.i, self.cfrac_dots.len());
            let go = match self.peek() {
                Tok::Num(_) => product.is_none(),
                Tok::Const(Constant::Pi) => true,
                Tok::Const(Constant::I) => !letters || self.is_bound("i", at),
                Tok::Var(v) => {
                    let next = self.toks.get(at + 1).map(|t| &t.tok);
                    // 微分形式の dx・dθ（sin x dx の d は文字でない）
                    let differential = product.is_some() && v == "d" && matches!(next, Some(Tok::Var(_)));
                    !differential && !self.rels.contains(v) && !self.names.contains(v)
                }
                _ => false,
            };
            if !go {
                break;
            }
            let back = |p: &mut Self| {
                p.i = at;
                p.cfrac_dots.truncate(dots);
            };
            let Ok(factor) = self.power() else {
                back(self);
                break;
            };
            let base = match &factor {
                Expr::Bin(BinOp::Pow, b, _) => &**b,
                f => f,
            };
            let letter = match base {
                Expr::Num(_) | Expr::Const(_) => None,
                Expr::Var(n) | Expr::Index { name: n, .. } | Expr::Prime { name: n, .. } if is_coordinate_letter(n) => Some(true),
                Expr::Var(n) | Expr::Index { name: n, .. } if is_coefficient_letter(n) || self.is_bound(n, at) => Some(false),
                _ => {
                    back(self);
                    break;
                }
            };
            let mut vars = Vec::new();
            factor.collect_vars(&mut vars);
            // ⋃ の番号の i は、まだ虚数単位の字句（[`Parser::index_set`] が後で直す）
            let bound = vars.iter().any(|v| self.is_bound(v, at)) || (uses_i(&factor) && self.is_bound("i", at));
            let pi = matches!(factor, Expr::Const(Constant::Pi));
            tail = match tail {
                _ if bound => Some((letter == Some(true), false)),
                Some((coordinate, _)) if pi => Some((coordinate, true)),
                _ => None,
            };
            letters |= letter.is_some();
            product = Some(match product {
                Some(p) => Expr::Bin(BinOp::Mul, Box::new(p), Box::new(factor)),
                None => factor,
            });
        }
        let product = product?;
        Some(match tail {
            Some((coordinate, after)) if if coordinate { after } else { uses_pi(&product) } => self.bound_tail(product),
            _ => product,
        })
    }

    /// 字句 `at` の所で束縛している名前か（[`crate::bound::scopes`]）
    fn is_bound(&self, name: &str, at: usize) -> bool {
        self.bound.iter().any(|s| s.name == name && (s.from..s.to).contains(&at))
    }

    /// 束縛した名前で終わる π の積に続く、数の分母（cos kπ/3・cos 2πk/5）。束縛した名前が座標の文字なら π が後ろに続くときだけ
    /// （cos t/2・cos 2πt/3 は、今までどおり割り算が外）
    fn bound_tail(&mut self, product: Expr) -> Expr {
        let number = matches!(self.toks.get(self.i + 1).map(|t| &t.tok), Some(Tok::Num(_)));
        if *self.peek() == Tok::Slash && number {
            let start = self.i;
            self.next();
            match self.power() {
                Ok(d) => return Expr::Bin(BinOp::Div, Box::new(product), Box::new(d)),
                Err(_) => self.i = start,
            }
        }
        product
    }

    fn call(&mut self, f: Func, pos: usize) -> Result<Expr, ParseError> {
        // Γ の導関数 Γ'(x) = Γ(x)ψ(x)・Γ''(x)（文書 21 の D2。latex.ts の \Gamma' がこの形で届く）
        // sin'(x)・erf'(1) も同じ（組み込みの 1 変数の関数。検算 q11）
        if *self.peek() == Tok::Prime {
            let mut order = 0;
            while *self.peek() == Tok::Prime {
                self.next();
                order += 1;
            }
            let name = if f == Func::Gamma { "Γ" } else { f.names()[0] };
            self.expect(Tok::LParen, &format!("{name}' の後の '('"))?;
            let args = self.args_until(Tok::RParen, "閉じ括弧 ')'")?;
            let [arg] = args.as_slice() else {
                return err(format!("{name}' の引数は 1 個です（{} 個あります）", args.len()), pos);
            };
            const T: &str = "#gamma";
            // erf' = 2/√π·e^{−x²} は、係数を丸めた数にしない（等式 erf'(1) = 2/(e√π) を示せるように）
            let own = |c: f64, up: bool| {
                let square = Expr::Bin(BinOp::Pow, Box::new(Expr::Var(T.into())), Box::new(Expr::Num(2.0)));
                let e = Expr::Call(Func::Exp, vec![if up { square } else { Expr::Neg(Box::new(square)) }]);
                Expr::Bin(BinOp::Mul, Box::new(Expr::Bin(BinOp::Div, Box::new(Expr::Num(c)), Box::new(Expr::Call(Func::Sqrt, vec![Expr::Const(Constant::Pi)])))), Box::new(e))
            };
            let (start, left) = match f {
                Func::Erf => (own(2.0, false), order - 1),
                Func::Erfc => (own(-2.0, false), order - 1),
                Func::Erfi => (own(2.0, true), order - 1),
                _ => (Expr::Call(f, vec![Expr::Var(T.into())]), order),
            };
            let d = crate::diff::diff_n(&start, T, left).map_err(|message| ParseError { message, pos })?;
            return Ok(d.substitute(&|v: &str| (v == T).then(|| arg.clone())));
        }
        // 括弧つきの −1 の指数 sin^((-1))(x)（LaTeX の \sin^{(-1)}・MathQuill で打った sin^(-1)）は、
        // 括弧の無い \sin^{-1} と同じ逆関数 arcsin x（#164・#337）。逆数は (sin x)^(-1) と書く
        if let Some((-1, len)) = self.paren_order() {
            let inverse = match f {
                Func::Sin => Func::Asin,
                Func::Cos => Func::Acos,
                Func::Tan => Func::Atan,
                Func::Sinh => Func::Asinh,
                Func::Cosh => Func::Acosh,
                Func::Tanh => Func::Atanh,
                _ => {
                    let name = f.names()[0];
                    return err(format!("{name}^(-1) はまだ使えません（逆関数なら逆関数の名前で、逆数なら ({name} x)^(-1) と書いてください）"), pos);
                }
            };
            for _ in 0..len {
                self.next();
            }
            return self.call(inverse, pos);
        }
        // sin^2(x) → (sin(x))^2
        let mut power = None;
        if *self.peek() == Tok::Caret {
            self.next();
            power = Some(self.primary()?);
        }

        let args = if *self.peek() == Tok::LParen {
            self.next();
            let mut args = vec![self.expr()?];
            while *self.peek() == Tok::Comma {
                self.next();
                args.push(self.expr()?);
            }
            self.expect(Tok::RParen, "閉じ括弧 ')'")?;
            args
        } else {
            // 括弧なし: 続けて書いた文字・数の積の全体が引数（sin xy = sin(xy)・sin x^2 = sin(x^2)・sin 2πx。[`Parser::product_argument`]）。
            // ほかは直後の 1 項（累乗を含む）だけ
            let mut arg = match self.product_argument() {
                Some(product) => product,
                None => self.power()?,
            };
            // cos cos ⋯ x: … のすぐ後ろの項は … と並べた積（入れ子の種。文書 19 の 2.2）
            if matches!(&arg, Expr::Op { op, args } if op == "ellipsis" && args.is_empty())
                && matches!(self.peek(), Tok::Num(_) | Tok::Var(_) | Tok::Const(_) | Tok::LParen)
            {
                let seed = self.power()?;
                arg = Expr::Bin(BinOp::Mul, Box::new(arg), Box::new(seed));
            }
            // 数の後ろの e（sin 2e^x = sin(2e^x)）
            if matches!(arg, Expr::Num(_)) {
                while matches!(self.peek(), Tok::Const(_)) {
                    let c = self.power()?;
                    arg = Expr::Bin(BinOp::Mul, Box::new(arg), Box::new(c));
                }
                if matches!(self.peek(), Tok::Var(_)) {
                    let v = self.power()?;
                    arg = Expr::Bin(BinOp::Mul, Box::new(arg), Box::new(v));
                }
            }
            vec![arg]
        };

        // max・min は 3 つ以上の引数も受け付け、2 つずつの入れ子にする（max(a, b, c) = max(a, max(b, c))）
        // gcd・lcm も同じ（gcd(a, b, c) = gcd(a, gcd(b, c))）
        let args = if matches!(f, crate::functions::Func::Max | crate::functions::Func::Min | crate::functions::Func::Gcd | crate::functions::Func::Lcm) && args.len() > 2 {
            let mut it = args.into_iter().rev();
            let last = it.next().unwrap();
            let nested = it.fold(last, |acc, a| Expr::Call(f, vec![a, acc]));
            match nested {
                Expr::Call(_, a) => a,
                _ => unreachable!(),
            }
        } else {
            args
        };
        if !f.arities().contains(&args.len()) {
            let counts: Vec<String> = f.arities().iter().map(|n| n.to_string()).collect();
            return err(
                format!("{} の引数は {} 個です（{} 個あります）", f.names()[0], counts.join(" か "), args.len()),
                pos,
            );
        }
        // n 乗根（#165）: cbrt(x) は surd(x, 3)。i のある行（複素数の式）では、読んだ後で主値の累乗 x^(1/n) にする（[`principal_roots`]）
        let (f, mut args) = if f == crate::functions::Func::Cbrt { (crate::functions::Func::Surd, args) } else { (f, args) };
        if f == crate::functions::Func::Surd && args.len() == 1 {
            args.push(Expr::Num(3.0));
        }
        let call = if f == Func::Mod { self.remainder(args, pos)? } else { Expr::Call(f, args) };
        Ok(match power {
            Some(p) => Expr::Bin(BinOp::Pow, Box::new(call), Box::new(p)),
            None => call,
        })
    }
}

/// 名前の頭（x1・x_max → x、omega0 → omega）
fn letter_head(name: &str) -> &str {
    name.split('_').next().unwrap_or(name).trim_end_matches(|c: char| c.is_ascii_digit())
}

/// 座標・角・媒介変数として使う文字か
fn is_coordinate_letter(name: &str) -> bool {
    matches!(
        letter_head(name),
        "x" | "y" | "z" | "w" | "t" | "u" | "v" | "s" | "r" | "X" | "Y" | "Z" | "theta" | "phi" | "rho" | "tau" | "psi" | "varphi" | "vartheta"
    )
}

/// 係数に使うギリシャ文字の名前（latex.ts が `{omega}` などの形で渡す。座標に使うものは [`is_coordinate_letter`]）
const GREEK_COEFFICIENTS: [&str; 24] = [
    "alpha", "beta", "gamma", "delta", "epsilon", "varepsilon", "zeta", "eta", "iota", "kappa", "lambda", "mu", "nu", "xi", "sigma", "chi", "omega",
    "Gamma", "Delta", "Lambda", "Omega", "Phi", "ell", "hbar",
];

/// w が量化の頭で点として動くか（`(w∈[-∞,∞]×[-∞,∞])`・`(w∈ℝ^(2))`）
fn point_w(chars: &[char]) -> bool {
    chars.windows(3).enumerate().filter(|(_, c)| *c == ['(', 'w', '∈']).any(|(k, _)| {
        let mut depth = 0;
        let set = chars[k..].iter().take_while(|c| {
            depth += i32::from(matches!(c, '(' | '[' | '⦃')) - i32::from(matches!(c, ')' | ']' | '⦄'));
            depth > 0
        });
        let set: Vec<char> = set.copied().collect();
        set.contains(&'×') || set.windows(3).any(|c| c == ['ℝ', '^', '('])
    })
}

/// 英字の名前がギリシャ文字か（添字の名前 `k_alpha` の見分け）
pub(crate) fn is_greek_letter(name: &str) -> bool {
    GREEK_COEFFICIENTS.contains(&name) || (name.len() > 1 && is_coordinate_letter(name))
}

/// 係数（パラメータ・周波数・添字）として使う文字か: 座標でない 1 文字か、ギリシャ文字
fn is_coefficient_letter(name: &str) -> bool {
    let head = letter_head(name);
    let mut chars = head.chars();
    let single = chars.next().is_some_and(char::is_alphabetic) && chars.next().is_none();
    !is_coordinate_letter(name) && (single || GREEK_COEFFICIENTS.contains(&head))
}

/// 虚数単位 i のある行（複素数の式）の n 乗根 `surd(x, n)` を、主値の累乗 x^(1/n) にする（#165。前と同じ値）。
/// 行が複素数の式かは、読んだ後の構文木で決める: Σ・Π・∫ の添字の i（`@sum(i, 1, 3)`）は虚数単位でない（#332。
/// 前は字句の i を数えたので、添字の i の行の ∛ が主値になっていた）
fn principal_roots(e: Expr) -> Expr {
    if uses_i(&e) { e.rewrite(&principal_root) } else { e }
}

/// 論理式の行の [`principal_roots`]
fn principal_roots_formula(f: Formula) -> Formula {
    let complex = std::cell::Cell::new(false);
    f.rewrite_exprs(&|e| {
        complex.set(complex.get() || uses_i(e));
        Some(e.clone())
    });
    if complex.get() { f.rewrite_exprs(&principal_root) } else { f }
}

/// `surd(x, n)` の節を x^(1/n) に（中の式も）
pub(crate) fn principal_root(e: &Expr) -> Option<Expr> {
    match e {
        Expr::Call(Func::Surd, args) if args.len() == 2 => {
            let x = args[0].rewrite(&principal_root);
            let n = args[1].rewrite(&principal_root);
            Some(Expr::Bin(BinOp::Pow, Box::new(x), Box::new(Expr::Bin(BinOp::Div, Box::new(Expr::Num(1.0)), Box::new(n)))))
        }
        Expr::Cond(c) => Some(Expr::Cond(Box::new(c.rewrite_exprs(&principal_root)))),
        Expr::Binder { op, var, args, body } if op == "int" && args.len() == 2 => upright(var, &args[0], &args[1], body),
        _ => None,
    }
}

/// 縦の直線の上の積分 $\int_{c-i\infty}^{c+i\infty}f(s)\,ds=\int_{-\infty}^{\infty}i\,f(c+is)\,ds$（ラプラス逆変換・メリン逆変換）。
/// 端の片方が $c$ なら半直線。実部の違う端（まっすぐな直線にならない）は None
fn upright(var: &str, lo: &Expr, hi: &Expr, body: &Expr) -> Option<Expr> {
    /// $c\pm i\infty$ の (c, ±1)
    fn end(e: &Expr) -> Option<(Expr, i32)> {
        let i = Expr::Const(Constant::I);
        let down = Expr::Neg(Box::new(i.clone()));
        match e {
            Expr::Bin(BinOp::Mul, a, b) if **a == down => Some((Expr::Num(0.0), -b.infinity_sign()?)),
            Expr::Neg(a) => end(a).map(|(c, s)| (if c == Expr::Num(0.0) { c } else { Expr::Neg(Box::new(c)) }, -s)),
            Expr::Bin(BinOp::Mul, a, b) if **a == i => Some((Expr::Num(0.0), b.infinity_sign()?)),
            Expr::Bin(BinOp::Mul, a, b) if **b == i => Some((Expr::Num(0.0), a.infinity_sign()?)),
            Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
                let (c, s) = end(b)?;
                (c == Expr::Num(0.0) && a.infinity_sign().is_none()).then(|| ((**a).clone(), if *op == BinOp::Add { s } else { -s }))
            }
            _ => None,
        }
    }
    let far = |s: i32| if s > 0 { Expr::Num(f64::INFINITY) } else { Expr::Neg(Box::new(Expr::Num(f64::INFINITY))) };
    let (c, ends) = match (end(lo), end(hi)) {
        (Some((c, s)), Some((d, t))) if c == d && s != t => (c, [far(s), far(t)]),
        (Some((c, s)), None) if c == *hi => (c, [far(s), Expr::Num(0.0)]),
        (None, Some((c, s))) if c == *lo => (c, [Expr::Num(0.0), far(s)]),
        _ => return None,
    };
    if c.uses_var(var) {
        return None;
    }
    let turned = Expr::Bin(BinOp::Mul, Box::new(Expr::Const(Constant::I)), Box::new(Expr::Var(var.into())));
    let at = if c == Expr::Num(0.0) { turned } else { Expr::Bin(BinOp::Add, Box::new(c), Box::new(turned)) };
    let f = body.rewrite(&principal_root).substitute(&|v| (v == var).then(|| at.clone()));
    Some(Expr::Binder { op: "int".into(), var: var.into(), args: ends.to_vec(), body: Box::new(Expr::Bin(BinOp::Mul, Box::new(Expr::Const(Constant::I)), Box::new(f))) })
}

/// 行に導関数の書き方（プライム `y'`・`y′`、`@diff`、括弧 2 重の階数 `y^((4))`（#330））があるか。常微分方程式の行を探す前の早い振り分け
pub fn may_have_derivative(source: &str) -> bool {
    source.contains('\'') || source.contains('′') || source.contains("@diff") || source.contains("^((")
}

/// ψ(x) = … と定義したときの関数の名前（[`definition_head`]。字句では digamma の名前。#333）
const PSI: &str = "psi";

/// 二重階乗 n!!（#331）。書いた数が整数なら Γ の厳密な形（偶数 2^{n/2}·Γ(n/2 + 1)、奇数 Γ(n + 2)/(2^{(n+1)/2}·Γ((n+3)/2))）。
/// 式なら実数への延長 2^{n/2}·Γ(n/2 + 1)·(2/π)^{(1 − cos πn)/4}（整数では同じ値。Wolfram の Factorial2 と同じ）
fn double_factorial(n: Expr) -> Expr {
    let num = |v: f64| Box::new(Expr::Num(v));
    let pow2 = |e: f64| Expr::Bin(BinOp::Pow, num(2.0), num(e));
    let gamma = |a: f64| Expr::Call(Func::Gamma, vec![Expr::Num(a)]);
    let mul = |a: Expr, b: Expr| Expr::Bin(BinOp::Mul, Box::new(a), Box::new(b));
    match n {
        Expr::Num(v) if v.fract() == 0.0 && v >= -1.0 && v.rem_euclid(2.0) == 0.0 => mul(pow2(v / 2.0), gamma(v / 2.0 + 1.0)),
        Expr::Num(v) if v.fract() == 0.0 && v >= -1.0 => {
            Expr::Bin(BinOp::Div, Box::new(gamma(v + 2.0)), Box::new(mul(pow2((v + 1.0) / 2.0), gamma((v + 3.0) / 2.0))))
        }
        n => {
            // 2^{n/2 + c}·Γ(n/2 + 1)/π^c（c = (1 − cos πn)/4。(2/π)^c を 2 と π に分けると、厳密値の道が √π を約せる）
            let half = Expr::Bin(BinOp::Div, Box::new(n.clone()), num(2.0));
            let cos = Expr::Call(Func::Cos, vec![mul(Expr::Const(Constant::Pi), n)]);
            let c = Expr::Bin(BinOp::Div, Box::new(Expr::Bin(BinOp::Sub, num(1.0), Box::new(cos))), num(4.0));
            let two = Expr::Bin(BinOp::Pow, num(2.0), Box::new(Expr::Bin(BinOp::Add, Box::new(half.clone()), Box::new(c.clone()))));
            let gamma = Expr::Call(Func::Gamma, vec![Expr::Bin(BinOp::Add, Box::new(half), num(1.0))]);
            let pi = Expr::Bin(BinOp::Pow, Box::new(Expr::Const(Constant::Pi)), Box::new(c));
            Expr::Bin(BinOp::Div, Box::new(mul(two, gamma)), Box::new(pi))
        }
    }
}

/// 式が虚数単位 i を使っているか（展開の前の記法の中も見る）
pub fn uses_i(e: &Expr) -> bool {
    match e {
        Expr::Const(Constant::I) => true,
        Expr::Num(_) | Expr::Const(_) | Expr::Var(_) | Expr::Prime { .. } | Expr::Cond(_) | Expr::Text(_) => false,
        Expr::Neg(a) => uses_i(a),
        Expr::Bin(_, a, b) => uses_i(a) || uses_i(b),
        Expr::Call(_, v) | Expr::Tuple(v) | Expr::List(v, ..) | Expr::Apply { args: v, .. } | Expr::Op { args: v, .. } | Expr::Matrix { items: v, .. } => v.iter().any(uses_i),
        Expr::Index { index, .. } => uses_i(index),
        Expr::Binder { args, body, .. } => args.iter().any(uses_i) || uses_i(body),
    }
}

/// 積の因子に π があるか（[`Parser::bound_tail`]）
fn uses_pi(e: &Expr) -> bool {
    match e {
        Expr::Const(Constant::Pi) => true,
        Expr::Bin(BinOp::Mul, a, b) => uses_pi(a) || uses_pi(b),
        _ => false,
    }
}

/// 文字列を構文木に変換する
pub fn parse(src: &str) -> Result<Expr, ParseError> {
    parse_with(src, &[])
}

/// 定義された関数の名前 `names` を知った上で、文字列を構文木に変換する（`f(x)` を呼び出しとして読む）
pub fn parse_with(src: &str, names: &[String]) -> Result<Expr, ParseError> {
    let (e, dots) = parse_raw_with(src, names)?;
    if dots.is_empty() {
        return Ok(e);
    }
    resolve_ellipsis(e, &dots)
}

/// [`parse_with`] の、… を読み分ける前の構文木と、… の字句の位置
fn parse_raw_with(src: &str, names: &[String]) -> Result<(Expr, Vec<usize>), ParseError> {
    let mut toks = tokenize(src)?;
    let mut dots = ellipsis_positions(src, &mut toks)?;
    let mut p = Parser { toks, i: 0, names, rels: crate::expand::relation_names(), cfrac_dots: Vec::new(), bound: Vec::new(), values_at: Vec::new(), literals: crate::modular::literals(src) };
    if *p.peek() == Tok::Eof {
        return err("式が空です", 0);
    }
    let e = p.expr()?;
    if *p.peek() != Tok::Eof {
        return err("ここで式が終わるはずです（余分な文字があります）", p.pos());
    }
    dots.retain(|d| !p.cfrac_dots.contains(d));
    Ok((principal_roots(e), dots))
}

/// … を読み分ける前の構文木（`ellipsis.rs` のテスト用）
#[cfg(test)]
pub(crate) fn parse_raw(src: &str) -> Result<Expr, ParseError> {
    parse_raw_with(src, &[]).map(|r| r.0)
}

/// 字句の … の位置（文字単位。左から）。循環小数（小数のすぐ後ろの … と上線。文書 19 の EL7）は先に分数の字句にする
fn ellipsis_positions(src: &str, toks: &mut Vec<Token>) -> Result<Vec<usize>, ParseError> {
    crate::ellipsis::decimal::rewrite(src, toks)?;
    Ok(toks.iter().filter(|t| t.tok == Tok::Ellipsis).map(|t| t.pos).collect())
}

/// 式の中の … を読み分けて書き直す（[`crate::ellipsis::resolve`]）。誤りの位置は、その … の字句の位置
fn resolve_ellipsis(e: Expr, dots: &[usize]) -> Result<Expr, ParseError> {
    crate::ellipsis::resolve(e).map_err(|r| ParseError { message: r.message, pos: dots.get(r.at).or(dots.first()).copied().unwrap_or(0) })
}

/// 連立の式を解析する。括弧の外の `,` で行に分け、行ごとに関係の連鎖 `a ∘ b ∘ c …` を読む
/// （`y = x, z = 0`・`x ≤ y ≤ z`・`0 ≤ x = y`）。関係の無い行もそのまま返す
///
/// ```text
/// system := chain (',' chain)*
/// chain  := expr (rel expr)*
/// ```
pub fn parse_system(src: &str) -> Result<Vec<Chain>, ParseError> {
    parse_system_with(src, &[])
}

/// 関数どうしの畳み込みの節 `f ⊛ g`（引数 2 つ。文書 25 の D6）
pub const CONVOLVE: &str = "convolve";

/// 番号つきの関数の呼び出しの節 `F_(n)(x)`: 引数は [名前（Var）, 番号, 引数…]（文書 25。[`Parser::indexed_call`]）
pub const INDEXED: &str = "#indexed";
/// 名前の並びに足す印: 関数の引数の名前 `S%by:u`（$S_u(a, b)$ を偏微分の値と読む。[`crate::expand::Defs::names`]）
pub const PARTIAL: &str = "%by:";

/// 定義の左辺 `c(i, j) =` の引数に i があれば、(名前, 引数の並び)。引数が名前か i でない・重なる形は None（文書 25 の FV0）
fn index_head(toks: &[Token]) -> Option<(String, Vec<String>)> {
    let Tok::Var(name) = &toks.first()?.tok else { return None };
    if toks.get(1)?.tok != Tok::LParen {
        return None;
    }
    let mut args: Vec<String> = Vec::new();
    let mut k = 2;
    loop {
        let a = match &toks.get(k)?.tok {
            Tok::Var(a) => a.clone(),
            Tok::Const(Constant::I) => "i".to_string(),
            _ => return None,
        };
        if args.contains(&a) || a == *name {
            return None;
        }
        args.push(a);
        match &toks.get(k + 1)?.tok {
            Tok::Comma => k += 2,
            Tok::RParen => break,
            _ => return None,
        }
    }
    (args.iter().any(|a| a == "i") && toks.get(k + 2)?.tok == Tok::Rel(Rel::Eq)).then(|| (name.clone(), args))
}

/// 字句の虚数単位 i を、番号の名前 i にする
fn index_letters(toks: &mut [Token]) {
    for t in toks {
        if t.tok == Tok::Const(Constant::I) {
            t.tok = Tok::Var("i".into());
        }
    }
}

/// 番号 i を引数に持つ関数の定義の左辺 `c(i, j) = …` なら、(名前, 引数の並び)。[`definition_head`] は i を虚数単位と見て受けない形
/// （文書 25 の FV0。定義にするかは [`crate::expand::Defs::parse`] が決める）
pub fn definition_head_indexed(src: &str) -> Option<(String, Vec<String>)> {
    index_head(&tokenize(src).ok()?)
}

/// 行が、名前 `name` の値の定義 `name = …` の形か（字句だけで見る）
pub(crate) fn assigns(src: &str, name: &str) -> bool {
    tokenize(src).is_ok_and(|t| matches!(t.as_slice(), [a, b, ..] if a.tok == Tok::Var(name.into()) && b.tok == Tok::Rel(Rel::Eq)))
}

/// 定義された関数の名前 `names` を知った上で、連立の式を解析する（[`parse_system`]）
pub fn parse_system_with(src: &str, names: &[String]) -> Result<Vec<Chain>, ParseError> {
    parse_system_reading(src, names, false)
}

/// [`parse_system_with`] と同じだが、行の i を全部、虚数単位でなく番号の名前（変数 `i`）と読む（文書 25。
/// 番号で引く行 `a_(n+1)(i, j) = …` を機能が自分で読むとき）
pub fn parse_system_indexed(src: &str, names: &[String]) -> Result<Vec<Chain>, ParseError> {
    parse_system_reading(src, names, true)
}

fn parse_system_reading(src: &str, names: &[String], index: bool) -> Result<Vec<Chain>, ParseError> {
    let mut toks = tokenize(src)?;
    // c(i, j) = … の行（c が i を引数に持つ関数の定義のときだけ）は、右辺の i も番号（Σ_{i=1}^{n} の添字と同じ）
    if index || index_head(&toks).is_some_and(|(name, _)| crate::expand::index_defined(&name)) {
        index_letters(&mut toks);
    }
    let dots = ellipsis_positions(src, &mut toks)?;
    let mut p = Parser { toks, i: 0, names, rels: crate::expand::relation_names(), cfrac_dots: Vec::new(), bound: Vec::new(), values_at: Vec::new(), literals: crate::modular::literals(src) };
    if *p.peek() == Tok::Eof {
        return err("式が空です", 0);
    }
    let mut out = Vec::new();
    loop {
        if matches!(p.peek(), Tok::Comma | Tok::Eof) {
            return err("`,` の前後に式を書いてください", p.pos());
        }
        let mut chain = Chain { exprs: Vec::new(), rels: Vec::new(), pos: vec![p.pos()] };
        chain.exprs.push(p.expr()?);
        while let Tok::Rel(r) = *p.peek() {
            p.next();
            chain.rels.push(r);
            chain.pos.push(p.pos());
            chain.exprs.push(p.expr()?);
        }
        out.push(chain);
        match p.peek() {
            Tok::Comma => {
                p.next();
            }
            Tok::Eof => break,
            _ => return err("ここで式が終わるはずです（余分な文字があります）", p.pos()),
        }
    }
    // d/dt (x, y) = (y, −x) は、成分ごとの x' = y, y' = −x
    if may_have_derivative(src) {
        out = crate::views::matrix_rows::split_rates(out);
    }
    // 行のどこかに虚数単位 i があれば、行全体の n 乗根を主値にする（[`principal_roots`]）
    if out.iter().any(|c| c.exprs.iter().any(uses_i)) {
        for c in &mut out {
            for e in &mut c.exprs {
                *e = e.rewrite(&principal_root);
            }
        }
    }
    let mut dots = dots;
    dots.retain(|d| !p.cfrac_dots.contains(d));
    if dots.is_empty() {
        return Ok(out);
    }
    // … は式ごとに読み分ける。誤りの位置を合わせるため、式ごとの … の数だけ位置を進める
    let mut rest: &[usize] = &dots;
    for chain in &mut out {
        for e in &mut chain.exprs {
            let n = crate::ellipsis::count(e);
            let (mine, after) = rest.split_at(n.min(rest.len()));
            rest = after;
            if n > 0 {
                *e = resolve_ellipsis(std::mem::replace(e, Expr::Num(0.0)), mine)?;
            }
        }
    }
    Ok(out)
}

// ---------------------------------------------------------------------------
// 論理式と集合（計画 M11）
// ---------------------------------------------------------------------------

/// 論理・集合の記号（この文字を含む式は、論理式として読む）
pub const LOGIC_CHARS: &str = "⟪⟫∧∨¬⇒⇐⇔⊕⊼⊽∩∪∖△∈∉∋≠⊤⊥∅ℝℤℕℂℚ⦃⦄ᶜ∁∂∼≼≺≽≻≋≅≃";

/// ∃! の 2 つ目の変数の名前（利用者が書けない名前）
pub(crate) fn other_name(var: &str) -> String {
    format!("{var}′")
}

/// ∃!x ∈ S, φ(x) を ∃x ∈ S, φ(x) ∧ ∀x, x′ ∈ S (φ(x) ∧ φ(x′) ⇒ x = x′) に（文書 31 の LF1）
fn unique_formula(var: &str, range: Option<Box<SetE>>, body: Formula) -> Formula {
    let other = other_name(var);
    let second = crate::logic::substitute(&body, &|v| (v == var).then(|| Expr::Var(other.clone())));
    let same = Formula::Chain(Chain { exprs: vec![Expr::Var(var.into()), Expr::Var(other.clone())], rels: vec![Rel::Eq], pos: vec![0, 0] });
    let inner = Formula::Implies(Box::new(Formula::And(vec![body.clone(), second])), Box::new(same));
    let all = |v: String, f: Formula| Formula::Quant { exists: false, var: v, range: range.clone(), body: Box::new(f) };
    let all = all(var.to_string(), all(other.clone(), inner));
    Formula::And(vec![Formula::Quant { exists: true, var: var.into(), range: range.clone(), body: Box::new(body) }, all])
}

/// ∃!(x, y) ∈ S, φ を、∃x ∃y φ と、φ を満たす 2 つの点はどの成分も等しい、の 2 つに
fn unique_point(vars: &[String], ranges: &[Option<Box<SetE>>], body: Formula) -> Formula {
    let second = crate::logic::substitute(&body, &|v| vars.iter().any(|w| w == v).then(|| Expr::Var(other_name(v))));
    let same = vars.iter().map(|v| Formula::Chain(Chain { exprs: vec![Expr::Var(v.clone()), Expr::Var(other_name(v))], rels: vec![Rel::Eq], pos: vec![0, 0] })).collect();
    let quant = |exists: bool, names: Vec<String>, f: Formula| {
        names.into_iter().zip(ranges.iter().cloned()).rev().fold(f, |f, (var, range)| Formula::Quant { exists, var, range, body: Box::new(f) })
    };
    let inner = Formula::Implies(Box::new(Formula::And(vec![body.clone(), second])), Box::new(Formula::And(same)));
    let others = vars.iter().map(|v| other_name(v)).collect();
    Formula::And(vec![quant(true, vars.to_vec(), body), quant(false, vars.to_vec(), quant(false, others, inner))])
}

/// 集合の包含の記号（文書 21 の RD14・D20）: ⊂ は ⊆ と同じ（等しくてもよい）、⊊ は真部分集合、⊄・⊈ は否定。⊃ の仲間は左右を入れ替えて読む
pub const SUBSET_CHARS: &str = "⊂⊆⊊⊃⊇⊋⊄⊈⊅⊉";

/// 論理式
#[derive(Debug, Clone, PartialEq)]
pub enum Formula {
    True,
    False,
    /// 関係の連鎖 a ≤ b < c
    Chain(Chain),
    /// a ≠ b
    Ne(Expr, Expr),
    Not(Box<Formula>),
    And(Vec<Formula>),
    Or(Vec<Formula>),
    Xor(Box<Formula>, Box<Formula>),
    Iff(Box<Formula>, Box<Formula>),
    Implies(Box<Formula>, Box<Formula>),
    Nand(Box<Formula>, Box<Formula>),
    Nor(Box<Formula>, Box<Formula>),
    /// 点 ∈ 集合
    In(Expr, SetE),
    /// 集合そのもの（その行の座標の点が属するという条件）
    Set(SetE),
    /// 添字で並べた「または」「かつ」 ⋃_{k ∈ S} A_k・⋂（`or` が true なら ⋃）。添字は `vars`（変数か変数の組）
    Big { or: bool, vars: Expr, cond: Box<Formula>, body: Box<Formula> },
    /// ∃・∀（`exists` が true なら ∃）。範囲は集合（文書 26 の 2.1）: `@exists(a, lo, hi) 中身` は閉区間 [lo, hi]、
    /// `@exists(a∈S) 中身` は集合 S（区間の開閉・有限集合・区間の和・ℤ・名前の集合）、範囲の無い `@exists(a)` は a ∈ ℝ（None）。
    /// ∃a ∈ S, φ は ∃a (a ∈ S ∧ φ)、∀a ∈ S, φ は ¬∃a ∈ S, ¬φ と同じ意味。範囲の中の名前は、この量化の外の名前（a の作用域は中身だけ）。
    /// 中身は、囲む括弧の終わり（無ければ行の終わり）まで。描く前に [`crate::logic::eliminate`] が消す（文書 13 の RL3）
    Quant { exists: bool, var: String, range: Option<Box<SetE>>, body: Box<Formula> },
}

impl Formula {
    /// 論理式の中の変数（{点 | 条件} の点の変数・⋃ の添字は外へ出さない）
    pub fn collect_vars(&self, out: &mut Vec<String>) {
        let push = |e: &Expr, out: &mut Vec<String>| e.collect_vars(out);
        match self {
            Formula::True | Formula::False => {}
            Formula::Chain(c) => c.exprs.iter().for_each(|e| push(e, out)),
            Formula::Ne(a, b) => {
                push(a, out);
                push(b, out);
            }
            Formula::Not(a) => a.collect_vars(out),
            Formula::And(v) | Formula::Or(v) => v.iter().for_each(|g| g.collect_vars(out)),
            Formula::Xor(a, b) | Formula::Iff(a, b) | Formula::Implies(a, b) | Formula::Nand(a, b) | Formula::Nor(a, b) => {
                a.collect_vars(out);
                b.collect_vars(out);
            }
            Formula::In(p, s) => {
                push(p, out);
                s.collect_vars(out);
            }
            Formula::Set(s) => s.collect_vars(out),
            Formula::Big { vars, cond, body, .. } => {
                let mut bound = Vec::new();
                vars.collect_vars(&mut bound);
                let mut inner = Vec::new();
                cond.collect_vars(&mut inner);
                body.collect_vars(&mut inner);
                for v in inner {
                    if !bound.contains(&v) && !out.contains(&v) {
                        out.push(v);
                    }
                }
            }
            Formula::Quant { var, range, body, .. } => {
                range.iter().for_each(|s| s.collect_vars(out));
                let mut inner = Vec::new();
                body.collect_vars(&mut inner);
                for v in inner {
                    if v != *var && !out.contains(&v) {
                        out.push(v);
                    }
                }
            }
        }
    }

    /// 中の式を全部 [`Expr::rewrite`] で置き換えた論理式（集合の端・要素・内包の点と条件も）
    pub fn rewrite_exprs(&self, f: &dyn Fn(&Expr) -> Option<Expr>) -> Formula {
        let bx = |g: &Formula| Box::new(g.rewrite_exprs(f));
        match self {
            Formula::True | Formula::False => self.clone(),
            Formula::Chain(c) => Formula::Chain(Chain { exprs: c.exprs.iter().map(|e| e.rewrite(f)).collect(), rels: c.rels.clone(), pos: c.pos.clone() }),
            Formula::Ne(a, b) => Formula::Ne(a.rewrite(f), b.rewrite(f)),
            Formula::Not(a) => Formula::Not(bx(a)),
            Formula::And(v) => Formula::And(v.iter().map(|g| g.rewrite_exprs(f)).collect()),
            Formula::Or(v) => Formula::Or(v.iter().map(|g| g.rewrite_exprs(f)).collect()),
            Formula::Xor(a, b) => Formula::Xor(bx(a), bx(b)),
            Formula::Iff(a, b) => Formula::Iff(bx(a), bx(b)),
            Formula::Implies(a, b) => Formula::Implies(bx(a), bx(b)),
            Formula::Nand(a, b) => Formula::Nand(bx(a), bx(b)),
            Formula::Nor(a, b) => Formula::Nor(bx(a), bx(b)),
            Formula::In(p, s) => Formula::In(p.rewrite(f), s.rewrite_exprs(f)),
            Formula::Set(s) => Formula::Set(s.rewrite_exprs(f)),
            Formula::Big { or, vars, cond, body } => Formula::Big { or: *or, vars: vars.rewrite(f), cond: bx(cond), body: bx(body) },
            Formula::Quant { exists, var, range, body } => Formula::Quant {
                exists: *exists,
                var: var.clone(),
                range: range.as_ref().map(|s| Box::new(s.rewrite_exprs(f))),
                body: bx(body),
            },
        }
    }
}

impl SetE {
    /// 閉区間 [lo, hi]
    pub fn closed(lo: Expr, hi: Expr) -> SetE {
        SetE::Interval { lo, hi, lo_open: false, hi_open: false }
    }

    /// 中の式を全部 [`Expr::rewrite`] で置き換えた集合（[`Formula::rewrite_exprs`]）
    pub fn rewrite_exprs(&self, f: &dyn Fn(&Expr) -> Option<Expr>) -> SetE {
        let bx = |s: &SetE| Box::new(s.rewrite_exprs(f));
        match self {
            SetE::Builder { point, cond } => SetE::Builder { point: point.rewrite(f), cond: Box::new(cond.rewrite_exprs(f)) },
            SetE::Named(_) | SetE::Numbers(_) | SetE::Empty => self.clone(),
            SetE::Finite(items) => SetE::Finite(items.iter().map(|e| e.rewrite(f)).collect()),
            SetE::Interval { lo, hi, lo_open, hi_open } => SetE::Interval { lo: lo.rewrite(f), hi: hi.rewrite(f), lo_open: *lo_open, hi_open: *hi_open },
            SetE::Product(parts) => SetE::Product(parts.iter().map(|p| p.rewrite_exprs(f)).collect()),
            SetE::Union(a, b) => SetE::Union(bx(a), bx(b)),
            SetE::Inter(a, b) => SetE::Inter(bx(a), bx(b)),
            SetE::Diff(a, b) => SetE::Diff(bx(a), bx(b)),
            SetE::SymDiff(a, b) => SetE::SymDiff(bx(a), bx(b)),
            SetE::Complement(a) => SetE::Complement(bx(a)),
            SetE::Boundary(a) => SetE::Boundary(bx(a)),
            SetE::Closure(a) => SetE::Closure(bx(a)),
            SetE::Interior(a) => SetE::Interior(bx(a)),
            SetE::Exterior(a) => SetE::Exterior(bx(a)),
            SetE::Inverse(a) => SetE::Inverse(bx(a)),
            SetE::Compose(a, b) => SetE::Compose(bx(a), bx(b)),
            SetE::Image(n, a) => SetE::Image(n.clone(), bx(a)),
            SetE::Preimage(n, a) => SetE::Preimage(n.clone(), bx(a)),
            SetE::Class(a, r) => crate::views::recursion::landed(SetE::Class(Box::new(a.rewrite(f)), r.clone())),
            SetE::Order(op, a, r) => SetE::Order(*op, bx(a), r.clone()),
        }
    }

    /// 逆関係・合成・像・逆像（文書 13 の RL4）・同値類（QT0）を含むか（名前の集合の定義はたどらない）
    pub fn has_derived(&self) -> bool {
        match self {
            SetE::Class(_, r) if crate::views::recursion::carrier(r) => false,
            SetE::Inverse(_) | SetE::Compose(..) | SetE::Image(..) | SetE::Preimage(..) | SetE::Class(..) | SetE::Order(..) => true,
            SetE::Builder { .. } | SetE::Named(_) | SetE::Numbers(_) | SetE::Empty | SetE::Finite(_) | SetE::Interval { .. } => false,
            SetE::Product(parts) => parts.iter().any(SetE::has_derived),
            SetE::Union(a, b) | SetE::Inter(a, b) | SetE::Diff(a, b) | SetE::SymDiff(a, b) => a.has_derived() || b.has_derived(),
            SetE::Complement(a) | SetE::Boundary(a) | SetE::Closure(a) | SetE::Interior(a) | SetE::Exterior(a) => a.has_derived(),
        }
    }

    /// ⋃・⋂ を含むか（名前の集合の定義はたどらない）
    pub fn has_big(&self) -> bool {
        fn formula(f: &Formula) -> bool {
            match f {
                Formula::Big { .. } => true,
                Formula::True | Formula::False | Formula::Chain(_) | Formula::Ne(..) => false,
                Formula::Not(a) | Formula::Quant { body: a, .. } => formula(a),
                Formula::And(v) | Formula::Or(v) => v.iter().any(formula),
                Formula::Xor(a, b) | Formula::Iff(a, b) | Formula::Implies(a, b) | Formula::Nand(a, b) | Formula::Nor(a, b) => formula(a) || formula(b),
                Formula::In(_, s) | Formula::Set(s) => s.has_big(),
            }
        }
        match self {
            SetE::Builder { cond, .. } => formula(cond),
            SetE::Named(_) | SetE::Numbers(_) | SetE::Empty | SetE::Finite(_) | SetE::Interval { .. } | SetE::Class(..) => false,
            SetE::Product(parts) => parts.iter().any(SetE::has_big),
            SetE::Union(a, b) | SetE::Inter(a, b) | SetE::Diff(a, b) | SetE::SymDiff(a, b) | SetE::Compose(a, b) => a.has_big() || b.has_big(),
            SetE::Complement(a) | SetE::Boundary(a) | SetE::Closure(a) | SetE::Interior(a) | SetE::Exterior(a) => a.has_big(),
            SetE::Inverse(a) | SetE::Image(_, a) | SetE::Preimage(_, a) | SetE::Order(_, a, _) => a.has_big(),
        }
    }

    pub(crate) fn collect_vars(&self, out: &mut Vec<String>) {
        match self {
            SetE::Builder { point, cond } => {
                let mut bound = Vec::new();
                point.collect_vars(&mut bound);
                let mut inner = Vec::new();
                cond.collect_vars(&mut inner);
                for v in inner {
                    if !bound.contains(&v) && !out.contains(&v) {
                        out.push(v);
                    }
                }
            }
            SetE::Interval { lo, hi, .. } => {
                lo.collect_vars(out);
                hi.collect_vars(out);
            }
            SetE::Finite(items) => items.iter().for_each(|e| e.collect_vars(out)),
            SetE::Product(parts) => parts.iter().for_each(|p| p.collect_vars(out)),
            SetE::Union(a, b) | SetE::Inter(a, b) | SetE::Diff(a, b) | SetE::SymDiff(a, b) => {
                a.collect_vars(out);
                b.collect_vars(out);
            }
            SetE::Complement(a) | SetE::Boundary(a) | SetE::Closure(a) | SetE::Interior(a) | SetE::Exterior(a) => a.collect_vars(out),
            SetE::Inverse(a) | SetE::Image(_, a) | SetE::Preimage(_, a) => a.collect_vars(out),
            SetE::Class(a, _) => a.collect_vars(out),
            SetE::Order(_, a, _) => a.collect_vars(out),
            SetE::Compose(a, b) => {
                a.collect_vars(out);
                b.collect_vars(out);
            }
            SetE::Named(_) | SetE::Numbers(_) | SetE::Empty => {}
        }
    }
}

/// 集合
#[derive(Debug, Clone, PartialEq)]
pub enum SetE {
    /// 内包的表記 {点 | 条件}
    Builder { point: Expr, cond: Box<Formula> },
    /// 名前を付けた集合（定義 `S = {…}`）
    Named(String),
    /// 要素を書き並べた有限集合 {1, 4, 9}
    Finite(Vec<Expr>),
    /// 区間（端は ±∞ でもよい）
    Interval { lo: Expr, hi: Expr, lo_open: bool, hi_open: bool },
    /// ℝ ℤ ℕ ℂ ℚ
    Numbers(char),
    Product(Vec<SetE>),
    Union(Box<SetE>, Box<SetE>),
    Inter(Box<SetE>, Box<SetE>),
    Diff(Box<SetE>, Box<SetE>),
    SymDiff(Box<SetE>, Box<SetE>),
    Complement(Box<SetE>),
    /// 境界 ∂A・閉包 Ā・内部 A°・外部 ext A（文書 11 の BD3。所属は点の近くを見て決まるので、点の条件の式にはしない）
    Boundary(Box<SetE>),
    Closure(Box<SetE>),
    Interior(Box<SetE>),
    Exterior(Box<SetE>),
    Empty,
    /// 逆関係 R⁻¹（`R^(-1)`。左右を入れ替えた関係。文書 13 の RL4）
    Inverse(Box<SetE>),
    /// 合成 S ∘ R（`Compose(S, R)`。R で行ってから S で行く。文書 13 の RL4）
    Compose(Box<SetE>, Box<SetE>),
    /// 像 f[A]（`f[A]`・`f(A)`。f は関数か関係の名前。文書 13 の RL4）
    Image(String, Box<SetE>),
    /// 逆像 f⁻¹[B]（`f^(-1)[B]`・`f^(-1)(B)`。文書 13 の RL4）
    Preimage(String, Box<SetE>),
    /// 同値類 [a]_R（`@class(a, R)`。{b ∣ a R b}。R は関係の名前・記号 ∼ ≼ ≺ ≽ ≻、または ≤ < ≥ > =。文書 13 の QT0）
    Class(Box<Expr>, String),
    /// 順序の集合（文書 13 の PO0）: 上界の集合 ub(S)・下界の集合 lb(S)・極大元 maximal(S)・極小元 minimal(S)。
    /// 3 つ目は順序の関係の名前・記号（`@ub(S, ≼)`。無ければ定義した ≼ か、実数の ≤・平面の成分ごとの ≤）。所属は [`crate::order`]
    Order(OrderOp, Box<SetE>, Option<String>),
}

/// 順序の集合の演算（文書 13 の PO0。[`SetE::Order`]）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrderOp {
    /// 上界の集合 ub(S)
    Ub,
    /// 下界の集合 lb(S)
    Lb,
    /// 極大元の集合 maximal(S)
    Maximal,
    /// 極小元の集合 minimal(S)
    Minimal,
}

impl OrderOp {
    /// `@ub` などの名前から
    pub fn of(name: &str) -> Option<OrderOp> {
        Some(match name {
            "ub" => OrderOp::Ub,
            "lb" => OrderOp::Lb,
            "maximal" => OrderOp::Maximal,
            "minimal" => OrderOp::Minimal,
            _ => return None,
        })
    }

    /// 名前（`ub` など）
    pub fn name(self) -> &'static str {
        match self {
            OrderOp::Ub => "ub",
            OrderOp::Lb => "lb",
            OrderOp::Maximal => "maximal",
            OrderOp::Minimal => "minimal",
        }
    }

    /// 上の側（上界・極大元）か
    pub fn upward(self) -> bool {
        matches!(self, OrderOp::Ub | OrderOp::Maximal)
    }
}

/// 順序の値の演算 `@supof(S)`・`@infof(S)`・`@maxof(S)`・`@minof(S)`（文書 13 の PO0。展開の段で数・点に書き換える）
pub const ORDER_VALUES: [&str; 4] = ["supof", "infof", "maxof", "minof"];

impl Parser<'_> {
    fn sym(&self) -> Option<char> {
        match self.peek() {
            Tok::Sym(c) => Some(*c),
            _ => None,
        }
    }

    /// 論理式（弱い順に `,` < ⇔ < ⇒・⇐ < ∨・∪・⊕・△・⊽ < ∧・∩・∖・⊼ < ¬ < 原子）。
    /// `,` は条件の区切り（かつ）で、いちばん弱い: `x < 0 ∨ y < 0, z > 0` は (x < 0 ∨ y < 0) ∧ z > 0
    fn formula(&mut self) -> Result<Formula, ParseError> {
        let mut parts = vec![self.cond_part(false)?];
        while *self.peek() == Tok::Comma {
            self.next();
            parts.push(self.cond_part(true)?);
        }
        let mut parts = shared_bounds_in_formulas(parts)?;
        Ok(if parts.len() == 1 { parts.pop().unwrap_or(Formula::True) } else { Formula::And(parts) })
    }

    /// 条件の並びの 1 つ。名前だけ（`x`）と、論理式として読めない式だけ（`|x|, |y| ≤ 1` の `|x|`・`x ≠ 0, ±1` の `±1`）は、
    /// 隣と組にする略記の候補として持つ（[`shared_bounds_in_formulas`]。組にならなければ、読んだときの誤りを出す）
    fn cond_part(&mut self, after_comma: bool) -> Result<CondPart, ParseError> {
        let start = self.i;
        let pos = self.pos();
        match self.equivalence() {
            Ok(Formula::Set(SetE::Named(n))) => Ok(CondPart::Bare { e: Expr::Var(n), pos, err: None }),
            Ok(f) => Ok(CondPart::F(f)),
            Err(first) => {
                self.i = start;
                match self.expr() {
                    Ok(e) if *self.peek() == Tok::Comma || (after_comma && self.ends_condition()) => Ok(CondPart::Bare { e, pos, err: Some(first) }),
                    _ => Err(first),
                }
            }
        }
    }

    /// 条件の並びの終わり（`)`・`;`・`⦄`・`∣`・行の終わり）
    fn ends_condition(&self) -> bool {
        matches!(self.peek(), Tok::RParen | Tok::Semi | Tok::Eof | Tok::Sym('⦄' | '∣'))
    }

    fn equivalence(&mut self) -> Result<Formula, ParseError> {
        let mut f = self.implication()?;
        while self.sym() == Some('⇔') {
            self.next();
            let g = self.implication()?;
            f = Formula::Iff(Box::new(f), Box::new(g));
        }
        Ok(f)
    }

    fn implication(&mut self) -> Result<Formula, ParseError> {
        let f = self.disjunction()?;
        match self.sym() {
            Some('⇒') => {
                self.next();
                Ok(Formula::Implies(Box::new(f), Box::new(self.implication()?)))
            }
            Some('⇐') => {
                self.next();
                Ok(Formula::Implies(Box::new(self.implication()?), Box::new(f)))
            }
            _ => Ok(f),
        }
    }

    fn disjunction(&mut self) -> Result<Formula, ParseError> {
        let mut f = self.conjunction(false)?;
        loop {
            let c = match self.sym() {
                Some(c @ ('∨' | '∪' | '⊕' | '⊙' | '△' | '⊽')) => c,
                _ => return Ok(f),
            };
            self.next();
            let g = self.conjunction(false)?;
            f = match c {
                '∨' | '∪' => Formula::Or(vec![f, g]),
                '⊽' => Formula::Nor(Box::new(f), Box::new(g)),
                // XNOR（一致。文書 9 の BL1）
                '⊙' => Formula::Iff(Box::new(f), Box::new(g)),
                _ => Formula::Xor(Box::new(f), Box::new(g)),
            };
        }
    }

    /// `comma` が true なら、`,` も「かつ」（集合の括弧・場合分けの中では false にしない。ここでは常に true）
    fn conjunction(&mut self, comma: bool) -> Result<Formula, ParseError> {
        let mut f = self.negation()?;
        loop {
            let c = match (self.peek(), self.sym()) {
                (Tok::Comma, _) if comma => ',',
                (_, Some(c @ ('∧' | '∩' | '∖' | '⊼'))) => c,
                _ => return Ok(f),
            };
            self.next();
            let g = self.negation()?;
            f = match c {
                '∖' => Formula::And(vec![f, Formula::Not(Box::new(g))]),
                '⊼' => Formula::Nand(Box::new(f), Box::new(g)),
                _ => Formula::And(vec![f, g]),
            };
        }
    }

    fn negation(&mut self) -> Result<Formula, ParseError> {
        if self.sym() == Some('¬') {
            self.next();
            return Ok(Formula::Not(Box::new(self.negation()?)));
        }
        let mut f = self.logic_atom()?;
        while self.sym() == Some('ᶜ') {
            self.next();
            f = Formula::Not(Box::new(f));
        }
        Ok(f)
    }

    /// `(` の後が論理式か（対応する `)` までの深さ 1 に、関係・論理・集合の記号があるか）
    fn paren_is_formula(&self) -> bool {
        self.paren_is_formula_at(self.i)
    }

    /// [`Self::paren_is_formula`] の、`self.toks[at]` の `(` から読む形。中身が括弧 1 つだけ（`((x < 1))`）なら、内側の括弧で決める（#338）
    fn paren_is_formula_at(&self, at: usize) -> bool {
        // (∀ε>0 …) ⇒ …: 量化で始まる括弧
        if matches!(self.toks.get(at + 1).map(|t| &t.tok), Some(Tok::Op(n)) if matches!(n.as_str(), "exists" | "forall" | "unique")) {
            return true;
        }
        if matches!(self.toks.get(at + 1).map(|t| &t.tok), Some(Tok::LParen)) {
            if let Some(close) = self.matching_close(at + 1) {
                if matches!(self.toks.get(close + 1).map(|t| &t.tok), Some(Tok::RParen)) {
                    return self.paren_is_formula_at(at + 1);
                }
            }
        }
        let mut depth = 0;
        for (k, t) in self.toks[at..].iter().enumerate() {
            match &t.tok {
                // 中置の関係の名前 (x R y)（文書 13 の RL1）
                Tok::Var(n) if depth == 1 && k > 0 && self.rels.contains(n) && value_end(&self.toks[at + k - 1].tok) => return true,
                Tok::LParen | Tok::LBracket | Tok::LMat => depth += 1,
                Tok::RParen | Tok::RBracket | Tok::RMat => {
                    depth -= 1;
                    if depth == 0 {
                        return false;
                    }
                }
                // 度の記号 45° は値の一部（#338）
                // クロネッカー積 (A⊗I)(I⊗B) も値の一部
                Tok::Sym('°' | '⊗') => {}
                Tok::Rel(_) | Tok::Sym(_) if depth == 1 => return true,
                Tok::Eof => return false,
                _ => {}
            }
        }
        false
    }

    /// `self.toks[open]` の開き括弧（`(`・`[`・行列）に対応する閉じ括弧の位置
    fn matching_close(&self, open: usize) -> Option<usize> {
        let mut depth = 0usize;
        for (k, t) in self.toks.iter().enumerate().skip(open) {
            match t.tok {
                Tok::LParen | Tok::LBracket | Tok::LMat => depth += 1,
                Tok::RParen | Tok::RBracket | Tok::RMat => {
                    depth = depth.checked_sub(1)?;
                    if depth == 0 {
                        return Some(k);
                    }
                }
                Tok::Eof => return None,
                _ => {}
            }
        }
        None
    }

    /// 今の所から、論理の記号の手前までに、集合の包含の記号があるか（深さ 0 だけを見る）
    fn subset_ahead(&self) -> bool {
        let mut depth = 0i32;
        for t in &self.toks[self.i..] {
            match &t.tok {
                Tok::LParen | Tok::LBracket | Tok::LMat | Tok::Sym('⦃') => depth += 1,
                Tok::RParen | Tok::RBracket | Tok::RMat | Tok::Sym('⦄') => {
                    depth -= 1;
                    if depth < 0 {
                        return false;
                    }
                }
                Tok::Sym(c) if depth == 0 && SUBSET_CHARS.contains(*c) => return true,
                Tok::Sym('∧' | '∨' | '¬' | '⇒' | '⇐' | '⇔' | '⊕' | '⊙' | '⊼' | '⊽' | '∈' | '∉' | '∋' | '≠') | Tok::Rel(_) | Tok::Comma | Tok::Op(_) if depth == 0 => return false,
                Tok::Eof => return false,
                _ => {}
            }
        }
        false
    }

    /// 今の所から、論理の記号の手前までが、集合どうしの = ・≠ か（文書 33 の TI2）: `S ≠ ∅`・`∅ = S ∩ T`・`A ∪ B = C`。
    /// 両側が集合と分かる形だけ（∅、または、集合の記号・集合の名前のある式どうし。`A ∩ x = 1` は「A かつ x = 1」のまま）。
    /// 行の全体が `S = ⦃x ∣ ∃y …⦄`・`F(n) = …` なら、文でなく定義の行
    fn set_equation_ahead(&self) -> bool {
        if self.i == 0 && self.defines_a_name() {
            return false;
        }
        // (集合と分かるか, ∅ だけか, 何かあるか)
        let mut side = (false, false, false);
        let mut left: Option<(bool, bool)> = None;
        // 区間 [c, c+1] だけの側（括弧 1 組・コンマ 1 つ）。もう片方がはっきり集合なら、集合
        let mut span = (0usize, 0usize, 0usize);
        let interval = |s: (usize, usize, usize)| s == (1, 1, 0);
        let mut left_span = false;
        let mut depth = 0i32;
        for (k, t) in self.toks.iter().enumerate().skip(self.i) {
            let tok = &t.tok;
            let ends = match tok {
                Tok::RParen | Tok::RBracket | Tok::RMat | Tok::Sym('⦄') if depth == 0 => true,
                Tok::Eof | Tok::Semi => true,
                Tok::Sym('∧' | '∨' | '¬' | '⇒' | '⇐' | '⇔' | '⊕' | '⊙' | '⊼' | '⊽' | '∣' | '∤') | Tok::Comma if depth == 0 => true,
                _ => false,
            };
            if ends {
                break;
            }
            match tok {
                Tok::Sym('≠') | Tok::Rel(Rel::Eq) if depth == 0 => {
                    if left.is_some() || !side.2 {
                        return false;
                    }
                    left = Some((side.0, side.1));
                    left_span = interval(span);
                    side = (false, false, false);
                    span = (0, 0, 0);
                    continue;
                }
                Tok::Sym('∈' | '∉' | '∋') | Tok::Rel(_) | Tok::Op(_) if depth == 0 => return false,
                _ => {}
            }
            if depth == 0 {
                let named = matches!(tok, Tok::Var(n) if !side.2 && crate::expand::is_set_name(n) && !(crate::expand::arrow_defined(n) && self.takes_a_number(k + 1)));
                let sign = matches!(tok, Tok::Sym('∩' | '∪' | '∖' | '△' | 'ᶜ' | '∁' | '∅' | '⦃' | 'ℝ' | 'ℤ' | 'ℕ' | 'ℂ' | 'ℚ'));
                side = (side.0 || named || sign, !side.2 && matches!(tok, Tok::Sym('∅')), true);
                match tok {
                    Tok::LParen | Tok::LBracket => span.0 += 1,
                    _ => span.2 += 1,
                }
            } else if depth == 1 {
                match tok {
                    Tok::Comma => span.1 += 1,
                    Tok::Semi | Tok::Sym('∣') | Tok::Rel(_) => span.2 += 1,
                    _ => {}
                }
            }
            match tok {
                Tok::LParen | Tok::LBracket | Tok::LMat | Tok::Sym('⦃') => depth += 1,
                Tok::RParen | Tok::RBracket | Tok::RMat | Tok::Sym('⦄') => depth -= 1,
                _ => {}
            }
        }
        left.is_some_and(|(set, empty)| side.2 && (empty || side.1 || (set && side.0) || set && interval(span) || side.0 && left_span))
    }

    /// 字句 `k` の括弧の中が、集合の名前・記号・区間の無い式か（矢印で書いた写像 f の f(a)・f(x + y) は数で、f(A)・f([0, 1]) は像）
    fn takes_a_number(&self, k: usize) -> bool {
        let Some(end) = self.close_of(k).filter(|_| self.at(k) == Some(&Tok::LParen)) else { return false };
        self.toks[k + 1..end].iter().all(|t| match &t.tok {
            Tok::Var(n) => !crate::expand::is_set_name(n) && !n.starts_with(|c: char| c.is_ascii_uppercase() || c == '{'),
            Tok::LBracket | Tok::RBracket | Tok::Comma | Tok::Op(_) | Tok::Sym(_) => false,
            _ => true,
        })
    }

    /// 行の全体が「名前 = …」・「名前(…) = …」で、右辺の後に論理の記号が無いか
    fn defines_a_name(&self) -> bool {
        let tok = |k: usize| self.toks.get(k).map(|t| &t.tok);
        let mut depth = 0i32;
        let mut outside = Vec::new();
        for t in &self.toks {
            match &t.tok {
                Tok::RParen | Tok::RBracket | Tok::RMat | Tok::Sym('⦄') => depth -= 1,
                open => {
                    if depth == 0 {
                        outside.push(open);
                    }
                    depth += i32::from(matches!(open, Tok::LParen | Tok::LBracket | Tok::LMat | Tok::Sym('⦃')));
                }
            }
        }
        let head = if outside.get(1) == Some(&&Tok::LParen) { 2 } else { 1 };
        matches!(tok(0), Some(Tok::Var(_)))
            && outside.get(head) == Some(&&Tok::Rel(Rel::Eq))
            && !outside.iter().any(|t| matches!(t, Tok::Sym('∧' | '∨' | '¬' | '⇒' | '⇐' | '⇔' | '⊕' | '⊙' | '⊼' | '⊽')))
    }

    /// 文の中の集合の相等。S ≠ ∅ は ∃t ∈ S、A = B は A ⊆ B かつ B ⊆ A（教科書の定義のとおり）
    fn set_equation(&mut self) -> Result<Formula, ParseError> {
        let a = self.set_expr()?;
        let equal = self.sym() != Some('≠');
        self.next();
        let b = self.set_expr()?;
        let quant = |exists: bool, s: &SetE, body: Formula| Formula::Quant { exists, var: "t′".into(), range: Some(Box::new(s.clone())), body: Box::new(body) };
        let within = |a: &SetE, b: &SetE| quant(false, a, Formula::In(Expr::Var("t′".into()), b.clone()));
        let f = match (&a, &b) {
            (SetE::Empty, SetE::Empty) => Formula::True,
            (s, SetE::Empty) | (SetE::Empty, s) => Formula::Not(Box::new(quant(true, s, Formula::True))),
            _ => Formula::And(vec![within(&a, &b), within(&b, &a)]),
        };
        Ok(match f {
            Formula::Not(some) if !equal => *some,
            f if !equal => Formula::Not(Box::new(f)),
            f => f,
        })
    }

    /// `@sup(v; 条件) 項` の頭の、動く名前の並び（`;` まで読む）。`@max(t,0,1)`・`@max(t∈…)` なら何も読まずに None（文書 33 の TI4）
    fn names_before_condition(&mut self) -> Option<Vec<String>> {
        let mut names = Vec::new();
        let mut k = self.i;
        loop {
            names.push(match &self.toks.get(k)?.tok {
                Tok::Var(v) => v.clone(),
                Tok::Const(Constant::I) => "i".to_string(),
                _ => return None,
            });
            match self.toks.get(k + 1)?.tok {
                Tok::Comma => k += 2,
                Tok::Semi => break,
                _ => return None,
            }
        }
        self.i = k + 2;
        Some(names)
    }

    /// $\sup_{\text{条件}}E$ は、定義のとおり $\sup\{E\mid\text{条件}\}$（`)` の前から、直後の項まで読む）。動く名前は外と混ざらない名前に替える
    /// （定義のある名前は動かさない: $\sup_{Av=b}$ の A）
    fn extremum_over(&mut self, name: &str, vars: &[String], cond: Formula) -> Result<Expr, ParseError> {
        self.expect(Tok::RParen, "閉じ括弧 ')'")?;
        let body = self.term()?;
        if let Some(e) = notation::tail_bound(name, vars, &cond, &body) {
            return Ok(e);
        }
        let own = |n: &str| vars.iter().any(|v| v == n) && !self.names.iter().any(|d| d == n);
        let cond = if vars.iter().all(|v| own(v)) { crate::value_logic::index_extremes::whole(vars, &cond).unwrap_or(cond) } else { cond };
        let fresh = |e: &Expr| {
            e.rewrite(&|x| match x {
                Expr::Var(n) if own(n) => Some(Expr::Var(format!("{n}′"))),
                Expr::Const(Constant::I) if own("i") => Some(Expr::Var("i′".into())),
                _ => None,
            })
        };
        let set = SetE::Builder { point: fresh(&body), cond: Box::new(cond.rewrite_exprs(&|e| Some(fresh(e)))) };
        Ok(Expr::Op { op: format!("{name}of"), args: vec![Expr::Cond(Box::new(Formula::Set(set)))] })
    }

    /// 文の中の集合の包含 A ⊆ B（∀t ∈ A, t ∈ B）。⊊ は、逆の包含が無いことも
    fn subset_atom(&mut self) -> Result<Formula, ParseError> {
        let a = self.set_expr()?;
        let pos = self.pos();
        let Some(c) = self.sym().filter(|c| SUBSET_CHARS.contains(*c)) else { return err("集合の包含は A ⊆ B の形で書いてください", pos) };
        self.next();
        let b = self.set_expr()?;
        let (a, b) = if "⊃⊇⊋⊅⊉".contains(c) { (b, a) } else { (a, b) };
        let within = |a: &SetE, b: &SetE| Formula::Quant {
            exists: false,
            var: "t′".into(),
            range: Some(Box::new(a.clone())),
            body: Box::new(Formula::In(Expr::Var("t′".into()), b.clone())),
        };
        let f = within(&a, &b);
        Ok(match c {
            '⊊' | '⊋' => Formula::And(vec![f, Formula::Not(Box::new(within(&b, &a)))]),
            '⊄' | '⊈' | '⊅' | '⊉' => Formula::Not(Box::new(f)),
            _ => f,
        })
    }

    fn logic_atom(&mut self) -> Result<Formula, ParseError> {
        if self.subset_ahead() {
            return self.subset_atom();
        }
        if self.set_equation_ahead() {
            return self.set_equation();
        }
        // ⋃_{k ∈ S} A_k・⋂（⋁・⋀ も）
        if let Tok::Op(name) = self.peek().clone() {
            if matches!(name.as_str(), "bigcup" | "bigcap" | "bigvee" | "bigwedge") {
                return self.big_atom(name);
            }
            // ∃・∀ `@exists(a, 0, 1) 中身`・`@exists(a) 中身`（a ∈ ℝ）。中身はいちばん弱い論理式（コンマの「かつ」も）で、
            // 囲む括弧・集合の括弧の終わり（無ければ行の終わり）まで（文書 13 の RL3）
            if matches!(name.as_str(), "exists" | "forall" | "unique") {
                return self.quantifier(name == "exists", name == "unique");
            }
        }
        match self.sym() {
            Some('⊤') => {
                self.next();
                return Ok(Formula::True);
            }
            Some('⊥') => {
                self.next();
                return Ok(Formula::False);
            }
            Some('⦃' | '∅' | 'ℝ' | 'ℤ' | 'ℕ' | 'ℂ' | 'ℚ' | '∁') => return Ok(Formula::Set(self.set_factor()?)),
            // ∂A の後に関係が続く（∂x < 1）のは、偏微分のつもりの書き方
            Some('∂') => {
                let pos = self.pos();
                let s = self.set_factor()?;
                if matches!(self.peek(), Tok::Rel(_)) {
                    return err(NOT_A_SET_AFTER_PARTIAL, pos);
                }
                return Ok(Formula::Set(s));
            }
            _ => {}
        }
        // 閉包・内部・外部 @cl(A)・@interior(A)・@ext(A)（文書 11 の BD3）・同値類 @class(a, ∼)（文書 13 の QT0）・順序の集合 @ub(S) など（PO0）
        if matches!(self.peek(), Tok::Op(n) if n == DERIVED || TOPOLOGY_OPS.contains(&n.as_str()) || RELATIVE_OPS.contains(&n.as_str()) || n == "class" || OrderOp::of(n).is_some()) {
            return Ok(Formula::Set(self.set_factor()?));
        }
        // 複素数の集合と並ぶ区間 A ∪ [2, 3]・ℂ ∖ (−∞, 0]（文書 26 の SN19）
        if matches!(self.peek(), Tok::LBracket | Tok::LParen) && crate::views::complex_sets::beside(&self.toks, self.i) {
            if let Some(s) = self.plain_set_body() {
                return Ok(Formula::Set(s));
            }
        }
        if *self.peek() == Tok::LParen && self.paren_is_formula() {
            self.next();
            let f = self.formula()?;
            self.expect(Tok::RParen, "閉じ括弧 ')'")?;
            return Ok(f);
        }
        self.relation_atom()
    }

    /// 番号つきの ⋃・⋂・⋁・⋀（[`logic_atom`](Self::logic_atom) から）
    #[inline(never)]
    fn big_atom(&mut self, name: String) -> Result<Formula, ParseError> {
        self.next();
        let (vars, cond, imaginary) = self.index_set(&name)?;
        let start = self.i;
        if let Some(f) = self.net_definition(&name, &vars, &cond)? {
            return Ok(f);
        }
        // 中身が区間 [n, n + 1]・番号つきの集合 A_(n)（文書 28 の 2.6）
        let body = match self.plain_set_body() {
            Some(s) => Formula::Set(s),
            None => self.negation()?,
        };
        let body = if imaginary { body.rewrite_exprs(&imaginary_to_index) } else { body };
        let (vars, cond, body) = crate::views::families::index_apart(vars, cond, body);
        // 平面・空間の集合の、終わりの無い番号の ⋃・⋂（文書 26 の SN17）
        if let Some(set) = matches!(name.as_str(), "bigcup" | "bigcap").then(|| crate::views::limits::endless(name == "bigcup", &vars, &cond, &body)).flatten() {
            return Ok(Formula::Set(set));
        }
        // 番号・点ごとの集合の、数の範囲を動く ⋃・⋂（⋃_{a ∈ [0, 1]} F_a）は ∃・∀（文書 26 の SN16）
        // 中身が集合でなく条件（区間を開いた 0 ≤ x ≤ t）のものと、⋂_{r>0} と範囲を不等式で書いたものも（整数だけを数えない。文書 34）
        let real = matches!(name.as_str(), "bigcup" | "bigcap").then(|| crate::views::nets::real_range(&vars, &cond)).flatten();
        let (cond, real) = match (real, &vars) {
            (Some(range), Expr::Var(v)) => {
                if crate::logic::as_set(&body).is_none() {
                    return Ok(Formula::Quant { exists: name == "bigcup", var: v.clone(), range: Some(Box::new(range)), body: Box::new(body) });
                }
                (Formula::In(vars.clone(), range), true)
            }
            _ => (cond, false),
        };
        // 族でない中身も、番号が実数の区間を動くなら同じ（⋃_{a ∈ [0, 1]} {(x, y) ∣ y = ax}。整数の 0・1 だけを数えない）
        let family = real || crate::views::families::over_reals(&cond) || (start..self.i).any(|k| crate::views::families::member_at(&self.toks, k).is_some());
        if let Some(set) = family.then(|| crate::views::families::quantified(name == "bigcup", &vars, &cond, &body)).flatten() {
            // 複素数の集合の ⋃・⋂ は、複素数の集合
            let set = crate::logic::as_set(&body).map_or(set.clone(), |b| crate::views::complex_sets::marked(set, &b));
            return Ok(Formula::Set(set));
        }
        return Ok(Formula::Big { or: name == "bigcup" || name == "bigvee", vars, cond: Box::new(cond), body: Box::new(body) });
    }

    /// 式で始まる原子: 関係の連鎖・≠・∣・∈・収束。`logic_atom` は括弧の中の論理式で何段も積むので、大きな枝を別の関数にする
    #[inline(never)]
    fn relation_atom(&mut self) -> Result<Formula, ParseError> {
        // 像・逆像だけの原子 f[A]・f^(-1)[B]（式としては読めない。文書 13 の RL4）
        if let Some(s) = self.image_atom() {
            return Ok(Formula::Set(s));
        }
        let pos = self.pos();
        let e = self.expr()?;
        if let Some(f) = self.relation_infix(e.clone())? {
            return Ok(f);
        }
        match (self.peek().clone(), self.sym()) {
            (Tok::Rel(r), _) => {
                let mut chain = Chain { exprs: vec![e], rels: vec![], pos: vec![pos] };
                let mut rel = Some(r);
                while let Some(r) = rel {
                    self.next();
                    chain.rels.push(r);
                    chain.pos.push(self.pos());
                    chain.exprs.push(self.expr()?);
                    rel = match self.peek() {
                        Tok::Rel(r) => Some(*r),
                        _ => None,
                    };
                }
                // 端の開いた最小・最大を片側に持つ不等式は ∃・∀ に（文書 26 の SN13）
                self.answers(chain)
            }
            (_, Some('≠')) => {
                self.next();
                Ok(Formula::Ne(e, self.expr()?))
            }
            // 割り切る d ∣ n（[`divides`]）
            (_, Some('∣')) => {
                self.next();
                Ok(divides(e, self.expr()?, pos))
            }
            // 割り切らない d ∤ n
            (_, Some('∤')) => {
                self.next();
                Ok(Formula::Not(Box::new(divides(e, self.expr()?, pos))))
            }
            (_, Some('∈')) => {
                self.next();
                let _beside = crate::bound::family::beside(&e);
                Ok(Formula::In(e, self.set_expr()?))
            }
            (_, Some('∉')) => {
                self.next();
                let _beside = crate::bound::family::beside(&e);
                Ok(Formula::Not(Box::new(Formula::In(e, self.set_expr()?))))
            }
            (_, Some('∋')) => {
                self.next();
                let p = self.expr()?;
                Ok(Formula::In(p, set_of_expr(e, pos)?))
            }
            // Σ … が収束・発散（文書 33 の TS4）
            (_, Some(c @ (CONVERGENT | DIVERGENT))) => {
                self.next();
                let f = crate::views::disc::condition::mark(e);
                Ok(if c == CONVERGENT { f } else { Formula::Not(Box::new(f)) })
            }
            _ => Ok(Formula::Set(set_of_expr(e, pos)?)),
        }
    }

    /// ∃・∀ の頭 `(a, lo, hi)`・`(a∈S)`・`((a, b)∈S)`・`(a)` と中身（[`Formula::Quant`]。`@exists`・`@forall` の字句の所から）。
    /// 組の範囲は名前ごとの入れ子にする（文書 26 の 2.1）: 直積 (a, b) ∈ A × B は ∃a ∈ A, ∃b ∈ B。直積に分けられない集合（関係の名前など）は
    /// 範囲を付けずに、所属を条件にする（∃a ∃b ((a, b) ∈ S ∧ φ)・∀a ∀b ((a, b) ∈ S ⇒ φ)）
    fn quantifier(&mut self, exists: bool, unique: bool) -> Result<Formula, ParseError> {
        let sym = if unique { "∃!" } else if exists { "∃" } else { "∀" };
        let pos = self.pos();
        self.next();
        self.expect(Tok::LParen, &format!("{sym} の後の '('"))?;
        let shape = || format!("{sym} の後には、{sym}a ∈ [0, 1], … の形で変数と範囲を書いてください");
        let mut vars = Vec::new();
        let tuple = *self.peek() == Tok::LParen;
        if tuple {
            self.next();
        }
        loop {
            let Tok::Var(var) = self.next().tok else { return err(shape(), pos) };
            vars.push(var);
            if !tuple {
                break;
            }
            match self.next().tok {
                Tok::Comma => {}
                Tok::RParen => break,
                _ => return err(shape(), pos),
            }
        }
        let range = if self.sym() == Some('∈') {
            self.next();
            Some(self.set_expr()?)
        } else if tuple {
            return err(shape(), pos);
        } else if *self.peek() == Tok::Comma {
            self.next();
            let lo = self.expr()?;
            self.expect(Tok::Comma, "','")?;
            let hi = self.expr()?;
            Some(SetE::closed(lo, hi))
        } else {
            None
        };
        self.expect(Tok::RParen, "閉じ括弧 ')'")?;
        let var = vars.join(", ");
        if matches!(self.peek(), Tok::Eof | Tok::RParen) || self.sym() == Some('⦄') {
            return err(format!("{sym}{var} の後に、条件を書いてください"), self.pos());
        }
        let mut body = self.formula()?;
        if unique && !tuple {
            return Ok(unique_formula(&var, range.map(Box::new), body));
        }
        let ranges: Vec<Option<Box<SetE>>> = match range {
            range if vars.len() == 1 => vec![range.map(Box::new)],
            Some(SetE::Product(parts)) if parts.len() == vars.len() => parts.into_iter().map(|s| Some(Box::new(s))).collect(),
            Some(set) => {
                let inside = Formula::In(Expr::Tuple(vars.iter().map(|v| Expr::Var(v.clone())).collect()), set);
                body = if exists || unique { Formula::And(vec![inside, body]) } else { Formula::Implies(Box::new(inside), Box::new(body)) };
                vec![None; vars.len()]
            }
            None => return err(shape(), pos),
        };
        if unique {
            return Ok(unique_point(&vars, &ranges, body));
        }
        Ok(vars.into_iter().zip(ranges).rev().fold(body, |body, (var, range)| Formula::Quant { exists, var, range, body: Box::new(body) }))
    }

    /// 中置の関係 `左 R 右`・`左 ∼ 右`（文書 13 の RL1）なら `(左の成分, 右の成分) ∈ R`。左・右が組なら成分を並べる（平面の点どうしの関係は 4 つ組）。
    /// ≽・≻ は、それ自身が定義されていなければ ≼・≺ の左右を入れ替えて読む（逆も）。右は式（和・差を含む）で、比較の記号とはつながない
    fn relation_infix(&mut self, left: Expr) -> Result<Option<Formula>, ParseError> {
        let pos = self.pos();
        let (name, swap) = match self.peek() {
            Tok::Var(n) if self.rels.contains(n) => (n.clone(), false),
            Tok::Sym(c @ ('∼' | '≼' | '≺' | '≽' | '≻' | '≋' | '≅' | '≃')) => {
                let c = *c;
                let flipped = match c {
                    '≼' => Some('≽'),
                    '≽' => Some('≼'),
                    '≺' => Some('≻'),
                    '≻' => Some('≺'),
                    _ => None,
                };
                if self.rels.contains(&c.to_string()) {
                    (c.to_string(), false)
                } else if let Some(f) = flipped.filter(|f| self.rels.contains(&f.to_string())) {
                    (f.to_string(), true)
                } else if flipped.is_some() {
                    // 定義していない ≼ ≺ ≽ ≻ は既定の順序（実数の ≤・平面の成分ごとの ≤。D13・文書 13 の PO0。所属は logic::member）
                    (c.to_string(), false)
                } else {
                    return err(format!("関係 {c} は定義されていません（x {c} y ⇔ … の行で定義してください）"), pos);
                }
            }
            _ => return Ok(None),
        };
        self.next();
        let right = self.expr()?;
        // 平面の点どうしの関係の、値が点の関数 M((1,3),(2,5)) ∼ (6,0) は、成分に開く（文書 34 の NS6）
        let wide = matches!(&left, Expr::Apply { .. } | Expr::Bin(..) | Expr::Neg(_)) || matches!(&right, Expr::Apply { .. } | Expr::Bin(..) | Expr::Neg(_));
        let wide = wide && crate::expand::set_def(&name).is_some_and(|s| crate::logic::arity(&s, &crate::expand::set_def) == Ok(4));
        let comps = |e: Expr| match e {
            Expr::Tuple(items) => items,
            Expr::Var(_) => vec![e],
            e if wide => crate::relation::order::flat_points(&e),
            e => vec![e],
        };
        let (a, b) = if swap { (right, left) } else { (left, right) };
        let mut items = comps(a);
        items.extend(comps(b));
        Ok(Some(Formula::In(Expr::Tuple(items), SetE::Named(name))))
    }

    /// ∈ の右の集合（弱い順に ∪・∖・△ < ∩ < × < 原子）
    fn set_expr(&mut self) -> Result<SetE, ParseError> {
        let mut s = self.set_inter()?;
        loop {
            let c = match self.sym() {
                Some(c @ ('∪' | '∖' | '△')) => c,
                _ => return Ok(s),
            };
            self.next();
            let t = self.set_inter()?;
            s = match c {
                '∪' => SetE::Union(Box::new(s), Box::new(t)),
                '∖' => SetE::Diff(Box::new(s), Box::new(t)),
                _ => SetE::SymDiff(Box::new(s), Box::new(t)),
            };
        }
    }

    fn set_inter(&mut self) -> Result<SetE, ParseError> {
        let mut s = self.set_product()?;
        while self.sym() == Some('∩') {
            self.next();
            s = SetE::Inter(Box::new(s), Box::new(self.set_product()?));
        }
        Ok(s)
    }

    fn set_product(&mut self) -> Result<SetE, ParseError> {
        let first = self.set_compose()?;
        let mut parts = vec![first];
        while *self.peek() == Tok::Cross {
            self.next();
            parts.push(self.set_compose()?);
        }
        Ok(if parts.len() == 1 { parts.pop().unwrap_or(SetE::Empty) } else { SetE::Product(parts) })
    }

    /// 関係の合成 S ∘ R（R で行ってから S。× より強い。文書 13 の RL4）
    fn set_compose(&mut self) -> Result<SetE, ParseError> {
        let mut s = self.set_factor()?;
        while *self.peek() == Tok::Compose {
            self.next();
            s = SetE::Compose(Box::new(s), Box::new(self.set_factor()?));
        }
        Ok(s)
    }

    /// 像 `f[A]`・`f(A)` と逆像 `f^(-1)[B]`・`f^(-1)(B)`（文書 13 の RL4）を集合の位置で読む。角括弧の中は集合の式、
    /// 丸括弧の中は集合の名前 1 つか、∖ などの付いた集合の式だけ（D11。`f(2)`・`f(x)` は像にしない）。当てはまらなければ何も読まずに None
    fn image_or_preimage(&mut self) -> Result<Option<SetE>, ParseError> {
        let Tok::Var(name) = self.peek().clone() else { return Ok(None) };
        let at = |k: usize| self.toks.get(self.i + k).map(|t| &t.tok);
        let one = |t: Option<&Tok>| matches!(t, Some(Tok::Num(n)) if *n == 1.0);
        // f^(-1)・f^-1 の字句の数
        let inverse = match (at(1), at(2), at(3)) {
            (Some(Tok::Caret), Some(Tok::LParen), Some(Tok::Minus)) if one(at(4)) && at(5) == Some(&Tok::RParen) => 5,
            (Some(Tok::Caret), Some(Tok::Minus), _) if one(at(3)) => 3,
            _ => 0,
        };
        let open = inverse + 1;
        let close = match at(open) {
            Some(Tok::LBracket) => Tok::RBracket,
            // 丸括弧は、中身が集合の名前 1 つ（座標・媒介変数でない名前）のときだけ
            Some(Tok::LParen) => match (at(open + 1), at(open + 2)) {
                (Some(Tok::Var(a)), Some(Tok::RParen)) if crate::expand::definable(a) => Tok::RParen,
                _ if inverse == 0 && self.image_at(self.i).is_some() => Tok::RParen,
                _ => return Ok(None),
            },
            _ => return Ok(None),
        };
        for _ in 0..=open {
            self.next();
        }
        let inner = self.set_expr()?;
        let what = if close == Tok::RBracket { "閉じ括弧 ']'" } else { "閉じ括弧 ')'" };
        self.expect(close, what)?;
        Ok(Some(if inverse > 0 { SetE::Preimage(name, Box::new(inner)) } else { SetE::Image(name, Box::new(inner)) }))
    }

    /// 同値類 `@class(a, R)`（文書 13 の QT0）。a は式（平面なら組）、R は関係の名前・記号 ∼ ≼ ≺ ≽ ≻・比較 ≤ < ≥ > =
    fn class_set(&mut self) -> Result<SetE, ParseError> {
        let pos = self.pos();
        self.next();
        self.expect(Tok::LParen, "@class の後の '('")?;
        let a = self.expr()?;
        self.expect(Tok::Comma, "','")?;
        let Some(rel) = self.relation_name() else {
            return err("同値類 [a]_R の下付きには、関係の名前か記号（∼ など）を書いてください", pos);
        };
        self.expect(Tok::RParen, "閉じ括弧 ')'")?;
        Ok(SetE::Class(Box::new(a), rel))
    }

    /// 関係の名前・記号 ∼ ≼ ≺ ≽ ≻・比較 = < ≤ > ≥ を 1 つ読む（同値類の下付き・順序の 2 つ目の引数）。違えば None（字句は進めたまま）
    fn relation_name(&mut self) -> Option<String> {
        Some(match self.next().tok {
            Tok::Var(n) => n,
            Tok::Sym(c @ ('∼' | '≼' | '≺' | '≽' | '≻' | '≋' | '≅' | '≃')) => c.to_string(),
            Tok::Rel(r) => match r {
                Rel::Eq => "=",
                Rel::Lt => "<",
                Rel::Le => "≤",
                Rel::Gt => ">",
                Rel::Ge => "≥",
            }
            .to_string(),
            _ => return None,
        })
    }

    /// 順序の演算の引数 `(集合)`・`(集合, 関係)`（文書 13 の PO0。`@ub`・`@supof` など。名前の字句は読んだ後）
    fn order_args(&mut self, name: &str) -> Result<(SetE, Option<String>), ParseError> {
        let pos = self.pos();
        // 点ごとの集合の 1 つ `@supof(F) (2)`（\sup F(2)。文書 26 の SN16）
        if let Some(set) = self.member_after_name()? {
            return Ok((set, None));
        }
        self.expect(Tok::LParen, &format!("@{name} の後の '('"))?;
        let set = self.set_expr()?;
        let rel = if *self.peek() == Tok::Comma {
            self.next();
            match self.relation_name() {
                Some(r) => Some(r),
                None => return err(format!("@{name} の 2 つ目には、順序の関係の名前か記号（≼ など）を書いてください"), pos),
            }
        } else {
            None
        };
        self.expect(Tok::RParen, "閉じ括弧 ')'")?;
        Ok((set, rel))
    }

    /// 論理式の原子の位置の像・逆像 `f[A]`・`f^(-1)[B]`（式としては読めない。文書 13 の RL4）。
    /// 集合として読めて、その後が原子の終わり（行の終わり・閉じ括弧・論理と集合の演算）なら、その集合。ほかは何も読まずに None
    fn image_atom(&mut self) -> Option<SetE> {
        let start = self.i;
        let Ok(Some(s)) = self.image_or_preimage() else {
            self.i = start;
            return None;
        };
        // 続く ∪・∩・ᶜ などの集合の演算は、論理式の側（∨・∧・¬）で読む
        let ends = matches!(self.peek(), Tok::Eof | Tok::RParen | Tok::Comma | Tok::Semi)
            || matches!(self.sym(), Some(c) if "∧∨∪∩∖△⊕⊙⊼⊽⇒⇐⇔⦄ᶜ".contains(c));
        if !ends {
            self.i = start;
            return None;
        }
        Some(s)
    }

    /// `(` か `[` の後に、深さ 1 のカンマがあるか（区間）。集合の括弧 ⦃ ⦄ の中のカンマは数えない
    /// （`∂(⦃(x, y, z) ∣ z = 0, x² + y² ≤ 1⦄)` を区間と読まない。文書 11 の BD6）
    /// `@lb(…)` の括弧の中が数の式か（文書 21 の D5）: 集合の記号・深さ 0 のカンマ（順序の関係）が無く、集合の名前 1 つでもない
    fn lb_is_number(&self) -> bool {
        if *self.peek() != Tok::LParen {
            return false;
        }
        let mut depth = 0usize;
        let mut inner: Vec<&Tok> = Vec::new();
        for t in &self.toks[self.i..] {
            match &t.tok {
                Tok::LParen | Tok::LBracket | Tok::LMat => depth += 1,
                Tok::RParen | Tok::RBracket | Tok::RMat => {
                    depth -= 1;
                    if depth == 0 {
                        break;
                    }
                }
                Tok::Comma | Tok::Semi if depth == 1 => return false,
                Tok::Sym(c) if "⦃⦄∣∪∩∖△ℝℤℕℂℚ∅ᶜ∁".contains(*c) => return false,
                Tok::Eof => return false,
                _ => {}
            }
            if depth >= 1 && !(depth == 1 && t.tok == Tok::LParen && inner.is_empty()) {
                inner.push(&t.tok);
            }
        }
        !matches!(inner.as_slice(), [Tok::Var(n)] if crate::expand::is_set_name(n))
    }

    fn bracket_has_comma(&self) -> bool {
        let mut depth = 0;
        for t in &self.toks[self.i..] {
            match &t.tok {
                Tok::LParen | Tok::LBracket | Tok::LMat | Tok::Sym('⦃') => depth += 1,
                Tok::RParen | Tok::RBracket | Tok::RMat | Tok::Sym('⦄') => {
                    depth -= 1;
                    if depth == 0 {
                        return false;
                    }
                }
                Tok::Comma if depth == 1 => return true,
                Tok::Eof => return false,
                _ => {}
            }
        }
        false
    }

    /// 式の族 ⦃φ∣ψ⦄（文書 26 の SN10。`start` は φ の始め、今の位置は φ の最初の関係の記号）。ψ が宣言した文字の ∃ の集合に直す
    fn family(&mut self, start: usize) -> Result<SetE, ParseError> {
        let relation = self.pos();
        self.i = start;
        // φ が読めない・区切りが無い波括弧は、今までの集合の書き方の誤り
        let shape = self.formula().ok();
        // 関数の名前だけで書いた水準集合 {f > t}（文書 28 の RL7）
        if let Some(set) = shape.as_ref().filter(|_| self.sym() == Some('⦄')).and_then(|f| self.level_set(f)) {
            self.next();
            return self.set_suffix(set);
        }
        let shape = shape.filter(|_| self.sym() == Some('∣'));
        let Some(shape) = shape else { return err(SET_FORMS, relation) };
        self.next();
        let from = self.pos();
        let cond = self.formula()?;
        if self.sym() != Some('⦄') {
            return err("集合の括弧 } が閉じていません", self.pos());
        }
        let to = self.pos();
        self.next();
        match crate::bound::family::set_of(shape, cond, (from, to)) {
            Some(set) => self.set_suffix(set),
            None => err(format!("{SET_FORMS}。式の族は {{y = a x ∣ a ∈ [0, 1]}} のように、動かす文字の範囲を書いてください"), relation),
        }
    }

    fn set_factor(&mut self) -> Result<SetE, ParseError> {
        // 括弧でくくっただけの集合（何段でも重なるので、下の大きな関数を積まない）
        if *self.peek() == Tok::LParen && !self.bracket_has_comma() {
            self.next();
            let s = self.set_expr()?;
            self.expect(Tok::RParen, "閉じ括弧 ')'")?;
            return self.set_suffix(s);
        }
        self.set_atom()
    }

    #[inline(never)]
    fn set_atom(&mut self) -> Result<SetE, ParseError> {
        let pos = self.pos();
        // 冪集合 𝒫(S)（同じ名前を決めていなければ。文を調べる `judge` が、部分集合を動く範囲として使う）
        if matches!((self.peek(), self.toks.get(self.i + 1).map(|t| &t.tok)), (Tok::Var(n), Some(Tok::LParen)) if matches!(n.as_str(), "cal_P" | "scr_P" | "frak_P" | "wp") && !crate::expand::is_slider(n) && !self.rels.contains(n)) {
            self.next();
            self.next();
            let inner = self.set_expr()?;
            self.expect(Tok::RParen, "閉じ括弧 ')'")?;
            return Ok(SetE::Image(crate::judge::POWER_SET.into(), Box::new(inner)));
        }
        let s = match (self.peek().clone(), self.sym()) {
            (_, Some('⦃')) => {
                self.next();
                let start = self.i;
                let point = self.expr()?;
                // 左が方程式・不等式なら、式の族 {y = ax ∣ a ∈ [1, 2]}（文書 26 の SN10）
                if matches!(self.peek(), Tok::Rel(_)) || self.sym() == Some('≠') {
                    return self.family(start);
                }
                // 要素を書き並べた有限集合 {1, 4, 9}
                if matches!(self.peek(), Tok::Comma) || self.sym() == Some('⦄') {
                    let mut items = vec![point];
                    while *self.peek() == Tok::Comma {
                        self.next();
                        items.push(self.expr()?);
                    }
                    if self.sym() != Some('⦄') {
                        return err("集合の括弧 } が閉じていません", self.pos());
                    }
                    self.next();
                    // 直積の冪 {0, 1}^(3)（文書 32 の BA1）
                    return self.set_suffix(SetE::Finite(items));
                }
                if self.sym() != Some('∣') {
                    return err(SET_FORMS, self.pos());
                }
                self.next();
                let cond = self.formula()?;
                if self.sym() != Some('⦄') {
                    return err("集合の括弧 } が閉じていません", self.pos());
                }
                self.next();
                // どこでも成り立たない複素数の条件 e^z = 0
                let s = if crate::views::complex_sets::vacant(&cond) { SetE::Builder { point, cond: Box::new(Formula::False) } } else { SetE::Builder { point, cond: Box::new(cond) } };
                // 条件「Σ … が収束」を、-1 ≤ x < 1 などの条件に（文書 33 の TS4）
                crate::views::disc::condition::settle_set(&s).unwrap_or(s)
            }
            (_, Some('∅')) => {
                self.next();
                SetE::Empty
            }
            (_, Some(c @ ('ℝ' | 'ℤ' | 'ℕ' | 'ℂ' | 'ℚ'))) => {
                self.next();
                // 行列の全体 ℝ^(2×3)（文書 35 の DT2。大きさの文字は、使う所でスライダーの値にする）
                self.matrix_space(c).unwrap_or(SetE::Numbers(c))
            }
            // 行列の全体 M_2(ℝ)・M_(2,3)(ℝ)
            (Tok::Var(n), _) if n.starts_with('M') && !self.names.contains(&n) && self.square_space().is_some() => {
                let (s, len) = self.square_space().unwrap_or((SetE::Empty, 1));
                self.i += len;
                s
            }
            (_, Some('∁')) => {
                self.next();
                SetE::Complement(Box::new(self.set_factor()?))
            }
            // 境界 ∂A（文書 11 の BD3）。後ろが集合でなければ、偏微分と間違えていないかを伝える
            (_, Some('∂')) => {
                self.next();
                let set_like = matches!(self.sym(), Some('⦃' | '∅' | 'ℝ' | 'ℤ' | 'ℕ' | 'ℂ' | 'ℚ' | '∁' | '∂'));
                match self.set_factor() {
                    Ok(s) => SetE::Boundary(Box::new(s)),
                    Err(e) if set_like => return Err(e),
                    Err(_) => return err(NOT_A_SET_AFTER_PARTIAL, pos),
                }
            }
            (Tok::Op(name), _) if TOPOLOGY_OPS.contains(&name.as_str()) => {
                self.next();
                let inner = Box::new(self.set_factor()?);
                match name.as_str() {
                    "cl" => SetE::Closure(inner),
                    "interior" => SetE::Interior(inner),
                    _ => SetE::Exterior(inner),
                }
            }
            // 導集合 E' `@derived(E)`
            (Tok::Op(name), _) if name == DERIVED => {
                self.next();
                SetE::Image(DERIVED.into(), Box::new(self.set_factor()?))
            }
            // 部分空間 Y の中での閉包・内部・境界・外部 `@relcl(Y) A`（文書 26 の SN22）
            (Tok::Op(name), _) if RELATIVE_OPS.contains(&name.as_str()) => {
                self.next();
                self.expect(Tok::LParen, &format!("@{name} の後の '('"))?;
                let space = self.set_expr()?;
                self.expect(Tok::RParen, "閉じ括弧 ')'")?;
                let inner = self.set_factor()?;
                crate::views::topology::relative(&name, space, inner)
            }
            (Tok::Op(name), _) if name == "class" => self.class_set()?,
            // ⋃_k {…}・⋂_k {…} を集合として（p ∈ ⋃_k {…}。文書 26 の SN6）
            (Tok::Op(name), _) if matches!(name.as_str(), "bigcup" | "bigcap") => {
                let f = self.logic_atom()?;
                match crate::logic::as_set(&f) {
                    Some(s) => s,
                    None => return err("⋃・⋂ の中身は、{(x, y) | 条件} のような集合で書いてください", pos),
                }
            }
            (Tok::Op(name), _) if OrderOp::of(&name).is_some() => {
                let op = OrderOp::of(&name).unwrap_or(OrderOp::Ub);
                self.next();
                let (set, rel) = self.order_args(&name.clone())?;
                SetE::Order(op, Box::new(set), rel)
            }
            (Tok::LParen | Tok::LBracket, _) if self.bracket_has_comma() => {
                let lo_open = *self.peek() == Tok::LParen;
                self.next();
                let lo = self.expr()?;
                self.expect(Tok::Comma, "','")?;
                let hi = self.expr()?;
                let hi_open = match self.next().tok {
                    Tok::RParen => true,
                    Tok::RBracket => false,
                    _ => return err("区間は [a, b]・(a, b)・[a, b) の形で書いてください", pos),
                };
                SetE::Interval { lo, hi, lo_open, hi_open }
            }
            _ => match self.notation_set()?.map_or_else(|| self.image_or_preimage(), |s| Ok(Some(s)))? {
                // 像・逆像 f[A]・f(A)・f^(-1)[B]（文書 13 の RL4）
                Some(s) => s,
                None => {
                    let e = self.power()?;
                    set_of_expr(e, pos)?
                }
            },
        };
        self.set_suffix(s)
    }

    /// `ℝ` の後ろの `^(r×c)`。大きさは数か文字 1 つ。違えば何も読まずに None
    fn matrix_space(&mut self, c: char) -> Option<SetE> {
        let at = |k: usize| self.toks.get(self.i + k).map(|t| &t.tok);
        let (r, k) = (self.size_at(self.i + 2)?, self.size_at(self.i + 4)?);
        let whole = c == 'ℝ' && at(0) == Some(&Tok::Caret) && at(1) == Some(&Tok::LParen) && at(3) == Some(&Tok::Cross) && at(5) == Some(&Tok::RParen);
        whole.then(|| {
            self.i += 6;
            SetE::Named(format!("{}{r}×{k})", crate::judge::matrices::SPACE))
        })
    }

    /// 今の字句からの `M_2(ℝ)`・`M_(2,3)(ℝ)`・`M_(2×3)(ℝ)`・`M_(n)(ℝ)` と、その字句の数
    fn square_space(&self) -> Option<(SetE, usize)> {
        let at = |k: usize| self.toks.get(self.i + k).map(|t| &t.tok);
        let Some(Tok::Var(name)) = at(0) else { return None };
        let (r, c, next) = if let Some(n) = name.strip_prefix('M').filter(|n| n.parse::<u8>().is_ok()) {
            (n.to_string(), n.to_string(), 1)
        } else {
            if name != "M" || (at(1), at(2)) != (Some(&Tok::Sub), Some(&Tok::LParen)) {
                return None;
            }
            let r = self.size_at(self.i + 3)?;
            match at(4)? {
                Tok::RParen => (r.clone(), r, 5),
                Tok::Comma | Tok::Cross if at(6) == Some(&Tok::RParen) => (r, self.size_at(self.i + 5)?, 7),
                _ => return None,
            }
        };
        let reals = at(next) == Some(&Tok::LParen) && at(next + 1) == Some(&Tok::Sym('ℝ')) && at(next + 2) == Some(&Tok::RParen);
        reals.then(|| (SetE::Named(format!("{}{r}×{c})", crate::judge::matrices::SPACE)), next + 3))
    }

    /// 行列の大きさの字句（正の整数か、文字 1 つ）
    fn size_at(&self, k: usize) -> Option<String> {
        match &self.toks.get(k)?.tok {
            Tok::Num(v) if *v >= 1.0 && v.fract() == 0.0 => Some(format!("{v}")),
            Tok::Var(n) => Some(n.clone()),
            _ => None,
        }
    }

    /// 集合の後ろの補集合 ᶜ・逆関係 ^(-1)
    fn set_suffix(&mut self, mut s: SetE) -> Result<SetE, ParseError> {
        loop {
            if self.sym() == Some('ᶜ') {
                self.next();
                s = SetE::Complement(Box::new(s));
                continue;
            }
            let at = |k: usize| self.toks.get(self.i + k).map(|t| &t.tok);
            // 内部 ⦃…⦄^(°)・ℚ^(°)・(A ∪ B)^(°)（名前の A^(°) は式の読み方 [`set_of_expr`] で。文書 26 の SN22）
            let ring = match (at(0), at(1), at(2), at(3)) {
                (Some(Tok::Sym('°')), ..) => 1,
                (Some(Tok::Caret), Some(Tok::Sym('°')), ..) => 2,
                (Some(Tok::Caret), Some(Tok::LParen), Some(Tok::Sym('°')), Some(Tok::RParen)) => 4,
                _ => 0,
            };
            if ring > 0 {
                (0..ring).for_each(|_| {
                    self.next();
                });
                s = SetE::Interior(Box::new(s));
                continue;
            }
            // 直積の冪 ℚ^(2)・[0, 1]^(3)（文書 26 の SN6）
            let times = |t: Option<&Tok>| match t {
                Some(Tok::Num(n)) if *n >= 1.0 && *n <= 4096.0 && n.fract() == 0.0 => Some(*n as usize),
                // 数をスライダーで決めた (-1, 1)^(n)
                Some(Tok::Var(v)) => crate::expand::sliders().get(v).map(|n| n.re).filter(|n| (1.0..=4096.0).contains(n) && n.fract() == 0.0).map(|n| {
                    crate::expand::note_params(std::slice::from_ref(v));
                    n as usize
                }),
                _ => None,
            };
            let power = match (at(0), at(1)) {
                (Some(Tok::Caret), Some(Tok::LParen)) if at(3) == Some(&Tok::RParen) => times(at(2)).map(|n| (n, 4)),
                (Some(Tok::Caret), t) => times(t).map(|n| (n, 2)),
                _ => None,
            };
            if let Some((n, skip)) = power {
                for _ in 0..skip {
                    self.next();
                }
                s = if n == 1 { s } else { SetE::Product(vec![s; n]) };
                continue;
            }
            // 括弧でくくった集合の逆関係 (S ∘ R)^(-1)（文書 13 の RL4）
            let one = |t: Option<&Tok>| matches!(t, Some(Tok::Num(n)) if *n == 1.0);
            let skip = match (at(0), at(1), at(2)) {
                (Some(Tok::Caret), Some(Tok::LParen), Some(Tok::Minus)) if one(at(3)) && at(4) == Some(&Tok::RParen) => 5,
                (Some(Tok::Caret), Some(Tok::Minus), _) if one(at(2)) => 3,
                _ => break,
            };
            for _ in 0..skip {
                self.next();
            }
            s = SetE::Inverse(Box::new(s));
        }
        Ok(s)
    }
}

/// 値の終わりの字句（数・名前・定数・閉じ括弧・プライム）。中置の関係の名前の前に来る字句（文書 13 の RL1）
fn value_end(t: &Tok) -> bool {
    matches!(t, Tok::Num(_) | Tok::Var(_) | Tok::Const(_) | Tok::RParen | Tok::RBracket | Tok::RMat | Tok::Prime | Tok::Bang)
}

/// 値の始めの字句（中置の関係の名前の後に来る字句）
fn value_start(t: &Tok) -> bool {
    matches!(t, Tok::Num(_) | Tok::Var(_) | Tok::Const(_) | Tok::Func(_) | Tok::Recip(..) | Tok::LParen | Tok::LBracket | Tok::LMat | Tok::Op(_) | Tok::Minus | Tok::Plus)
}

/// 行の中に、関係の名前 `rels` が中置の位置（前が値の終わり、後ろが値の始め）にあるか（`x R y`。文書 13 の RL1）。字句で見る
pub fn relation_infix(source: &str, rels: &[String]) -> bool {
    if rels.is_empty() {
        return false;
    }
    let Ok(toks) = tokenize(source) else { return false };
    toks.windows(3).any(|w| matches!(&w[1].tok, Tok::Var(n) if rels.contains(n)) && value_end(&w[0].tok) && value_start(&w[2].tok))
}

/// `x≈y⇔…` の行で関係と決めた ≈（決めていない ≈ は近似の記号）。`textbook/classes.rs` が替える
pub(crate) const DEFINED_APPROX: char = '≋';

/// ⇔ で関係を定義する行の頭 `左 名前 右 ⇔ 条件`（文書 13 の RL1）なら、(名前, 左の変数, 右の変数, 条件の文字列)。字句だけで決める
/// （[`definition_head`] と同じ考え）。左・右は 1 つの変数か 2 つの変数の組で、変数は全部違う。名前は 1 文字の名前か記号 ∼ ≼ ≺ ≽ ≻
pub fn relation_head(src: &str) -> Option<(String, Vec<String>, Vec<String>, String)> {
    let toks = tokenize(src).ok()?;
    let mut k = 0;
    let side = |k: &mut usize| -> Option<Vec<String>> {
        match &toks.get(*k)?.tok {
            Tok::Var(v) => {
                *k += 1;
                Some(vec![v.clone()])
            }
            Tok::LParen => {
                let (Tok::Var(a), Tok::Comma, Tok::Var(b), Tok::RParen) = (&toks.get(*k + 1)?.tok, &toks.get(*k + 2)?.tok, &toks.get(*k + 3)?.tok, &toks.get(*k + 4)?.tok) else {
                    return None;
                };
                *k += 5;
                Some(vec![a.clone(), b.clone()])
            }
            _ => None,
        }
    };
    let left = side(&mut k)?;
    let name = match &toks.get(k)?.tok {
        Tok::Var(n) if n.chars().count() == 1 => n.clone(),
        Tok::Sym(c @ ('∼' | '≼' | '≺' | '≽' | '≻' | '≋' | '≅' | '≃')) => c.to_string(),
        _ => return None,
    };
    k += 1;
    let right = side(&mut k)?;
    let iff = toks.get(k)?;
    if iff.tok != Tok::Sym('⇔') || left.len() != right.len() {
        return None;
    }
    let mut all: Vec<&String> = left.iter().chain(&right).collect();
    all.sort();
    all.dedup();
    if all.len() != left.len() * 2 || all.iter().any(|v| **v == name) {
        return None;
    }
    let cond: String = src.chars().skip(iff.pos + 1).collect();
    (!cond.trim().is_empty()).then(|| (name, left, right, cond.trim().to_string()))
}

/// 閉包・内部・外部の演算子の名前（`@cl(A)`・`@interior(A)`・`@ext(A)`。文書 11 の BD3）
/// 導集合の命令。集合の木では、この名前の像 [`SetE::Image`] として持ち、[`crate::views::topology`] が区間と点に直す
pub const DERIVED: &str = "derived";
pub const TOPOLOGY_OPS: [&str; 3] = ["cl", "interior", "ext"];

/// 部分空間の中での閉包・内部・境界・外部の演算子の名前（`@relcl(Y) A`。文書 26 の SN22）
pub const RELATIVE_OPS: [&str; 4] = ["relcl", "relint", "relbd", "relext"];

/// 割り切る d ∣ n（整数。n = dk となる整数 k がある。文書 26 の D8）: d ≠ 0 なら n mod d = 0、d = 0 なら n = 0。
/// d か n が書いた数なら、要らない場合を省く（正の数 d なら、mod(n, d) = 0 と 1 ≤ d）
fn divides(d: Expr, n: Expr, pos: usize) -> Formula {
    let mk = |exprs: Vec<Expr>, rel: Rel| Formula::Chain(Chain { pos: vec![pos; exprs.len()], exprs, rels: vec![rel] });
    let number = |e: &Expr| match e {
        Expr::Num(v) => Some(*v),
        Expr::Neg(a) => if let Expr::Num(v) = &**a { Some(-v) } else { None },
        _ => None,
    };
    let zero = |e: Expr| mk(vec![e, Expr::Num(0.0)], Rel::Eq);
    // 文字だけの辺の等式 n = 0 は、n の範囲の宣言（`bound.rs`）と読まれるので、「0 でない」の否定で書く
    let nothing = |e: Expr| Formula::Not(Box::new(Formula::Ne(e, Expr::Num(0.0))));
    match number(&d) {
        Some(0.0) => return nothing(n),
        Some(v) => {
            let d = Expr::Num(v.abs());
            return Formula::And(vec![zero(Expr::Call(Func::Mod, vec![n, d.clone()])), mk(vec![Expr::Num(1.0), d], Rel::Le)]);
        }
        None => {}
    }
    let never = number(&n).is_some_and(|v| v != 0.0);
    let other = Formula::And(vec![zero(Expr::Call(Func::Mod, vec![n.clone(), d.clone()])), Formula::Ne(d.clone(), Expr::Num(0.0))]);
    if never { other } else { Formula::Or(vec![other, Formula::And(vec![nothing(d), nothing(n)])]) }
}

/// Σ_{d ∣ n}・Π_{d ∣ n} の条件: 書き手の慣習で d は正の約数だけなので、[`divides`] の形を mod(n, d) = 0 と 1 ≤ d に
fn positive_divisors(f: &Formula) -> Formula {
    /// mod(n, d) = 0 ∧ d ≠ 0 の、初めの式と d
    fn pair(f: &Formula) -> Option<(&Formula, &Expr)> {
        let Formula::And(v) = f else { return None };
        let [first @ Formula::Chain(c), Formula::Ne(d, Expr::Num(0.0))] = v.as_slice() else { return None };
        matches!(&c.exprs[0], Expr::Call(Func::Mod, args) if args.last() == Some(d)).then_some((first, d))
    }
    let positive = |f: &Formula| {
        let (first, d) = pair(f)?;
        // d² ∣ n は、d が 1 以上
        let base = match d {
            Expr::Bin(BinOp::Pow, v, k) if matches!((&**v, &**k), (Expr::Var(_), Expr::Num(k)) if *k >= 1.0 && k.fract() == 0.0) => v,
            d => d,
        };
        let one = Formula::Chain(Chain { exprs: vec![Expr::Num(1.0), base.clone()], rels: vec![Rel::Le], pos: vec![0, 0] });
        Some(Formula::And(vec![first.clone(), one]))
    };
    let whole = positive(f).or_else(|| match f {
        // d = 0 かつ n = 0 の側は、正の約数には無い
        Formula::Or(v) if v.len() == 2 && matches!(&v[1], Formula::And(z) if z.len() == 2) => positive(&v[0]),
        _ => None,
    });
    whole.unwrap_or_else(|| match f {
        Formula::And(v) => Formula::And(v.iter().map(positive_divisors).collect()),
        Formula::Or(v) => Formula::Or(v.iter().map(positive_divisors).collect()),
        Formula::Not(a) => Formula::Not(Box::new(positive_divisors(a))),
        f => f.clone(),
    })
}

/// `∂` の後が集合でないときの誤り（文書 11 の BD3）
pub const NOT_A_SET_AFTER_PARTIAL: &str = "∂ の後には集合を書いてください（偏微分は ∂/∂x の形で）";

/// 度 x·π/180（[`Parser::after_primary`] が作り、[`set_of_expr`] が「底が集合なら内部」と読む）
fn degrees(base: Expr) -> Expr {
    let per = Expr::Bin(BinOp::Div, Box::new(Expr::Const(Constant::Pi)), Box::new(Expr::Num(180.0)));
    Expr::Bin(BinOp::Mul, Box::new(base), Box::new(per))
}

/// [`degrees`] の形なら底
fn degree_base(e: &Expr) -> Option<&Expr> {
    match e {
        Expr::Bin(BinOp::Mul, a, d) => match &**d {
            Expr::Bin(BinOp::Div, p, n) if matches!(**p, Expr::Const(Constant::Pi)) && matches!(**n, Expr::Num(v) if v == 180.0) => Some(a),
            _ => None,
        },
        _ => None,
    }
}

/// 式として読んだものを集合にする（名前 `S`、補集合 `S^(c)`、閉包 `conj(S)`（LaTeX の \overline{S}）、内部 `S^(°)`）
fn set_of_expr(e: Expr, pos: usize) -> Result<SetE, ParseError> {
    // 番号・点ごとの集合の 1 つ F_2・F_b・F(3)（文書 26 の SN16）
    if let Some(s) = crate::views::families::of_expr(&e) {
        return Ok(s);
    }
    if let Some(a) = degree_base(&e) {
        return Ok(SetE::Interior(Box::new(set_of_expr(a.clone(), pos)?)));
    }
    match e {
        Expr::Var(n) => Ok(SetE::Named(n)),
        Expr::Call(Func::Conj, mut args) if args.len() == 1 => Ok(SetE::Closure(Box::new(set_of_expr(args.remove(0), pos)?))),
        Expr::Bin(BinOp::Pow, a, c) if matches!(&*c, Expr::Var(v) if v == "c") => Ok(SetE::Complement(Box::new(set_of_expr(*a, pos)?))),
        // 有限の関係の閉包 R*・R⁺
        Expr::Bin(BinOp::Pow, a, c) if matches!((&*a, &*c), (Expr::Var(n), Expr::Var(v)) if v == "∗" && crate::expand::definable(n)) => {
            let Expr::Var(n) = *a else { return err(NOT_A_CONDITION, pos) };
            Ok(SetE::Named(crate::relation::closure::name(&n, true)))
        }
        Expr::Op { op, args } if op == "pinv" && matches!(args.as_slice(), [Expr::Var(_)]) => {
            let Some(Expr::Var(n)) = args.into_iter().next() else { return err(NOT_A_CONDITION, pos) };
            Ok(SetE::Named(crate::relation::closure::name(&n, false)))
        }
        // 名前の集合の直積の冪 D^(2)
        Expr::Bin(BinOp::Pow, a, k)
            if matches!((&*a, &*k), (Expr::Var(n), Expr::Num(k)) if k.fract() == 0.0 && (2.0..=64.0).contains(k)
                && (crate::expand::is_set_name(n) || n.starts_with(|c: char| c.is_ascii_uppercase()) && !crate::expand::is_slider(n))) =>
        {
            let Expr::Num(k) = *k else { return err(NOT_A_CONDITION, pos) };
            Ok(SetE::Product(vec![set_of_expr(*a, pos)?; k as usize]))
        }
        // 逆関係 R^(-1)・合成 S ∘ R・像 f(A)・逆像 f^(-1)(B)（式として読んだ形。文書 13 の RL4）
        Expr::Bin(BinOp::Pow, a, k) if k.is_minus_one() => Ok(SetE::Inverse(Box::new(set_of_expr(*a, pos)?))),
        Expr::Op { op, mut args } if op == "compose" && args.len() == 2 => {
            let (b, a) = (args.pop().unwrap_or(Expr::Num(0.0)), args.pop().unwrap_or(Expr::Num(0.0)));
            Ok(SetE::Compose(Box::new(set_of_expr(a, pos)?), Box::new(set_of_expr(b, pos)?)))
        }
        // 番号・点ごとの集合の 1 つの像 f(C_n)（文書 26 の SN17）
        Expr::Apply { name, primes: 0, args } if args.len() == 1 && crate::views::families::of_expr(&args[0]).is_some() => {
            Ok(SetE::Image(name, Box::new(crate::views::families::of_expr(&args[0]).unwrap_or(SetE::Empty))))
        }
        Expr::Apply { name, primes: 0, mut args } if args.len() == 1 && matches!(&args[0], Expr::Var(a) if crate::expand::definable(a)) => {
            Ok(SetE::Image(name, Box::new(set_of_expr(args.remove(0), pos)?)))
        }
        Expr::Bin(BinOp::Mul, f, arg) => match (*f, *arg) {
            (Expr::Bin(BinOp::Pow, g, k), Expr::Var(a)) if k.is_minus_one() && crate::expand::definable(&a) => match *g {
                Expr::Var(g) => Ok(SetE::Preimage(g, Box::new(SetE::Named(a)))),
                _ => err(NOT_A_CONDITION, pos),
            },
            _ => err(NOT_A_CONDITION, pos),
        },
        _ => err(NOT_A_CONDITION, pos),
    }
}

/// 同値類を式の値の位置に書いたときの誤り（文書 13 の QT0）
const CLASS_AS_VALUE: &str = "同値類 [a]_R は集合なので、式の値としては使えません（行に [a]_R だけを書くか、x ∈ [a]_R・C = [a]_R の形で使ってください）";

/// 波括弧の中身が集合の書き方でないときの誤り
const SET_FORMS: &str = "集合は {(x, y) | 条件} か {1, 2, 3} の形で書いてください";

/// 条件の位置に、関係も集合も無い式があるときの誤り
const NOT_A_CONDITION: &str = "条件には、x < 1 のように =・< などを書いてください（集合なら、名前か {(x, y) | …} を書きます）";

/// 論理式を読む（計画 M11）。`names` は定義された関数の名前
pub fn parse_formula(src: &str, names: &[String]) -> Result<Formula, ParseError> {
    crate::bound::family::begin();
    let mut toks = tokenize(src)?;
    let bound = crate::bound::scopes(&mut toks);
    let mut p = Parser { toks, i: 0, names, rels: crate::expand::relation_names(), cfrac_dots: Vec::new(), bound, values_at: Vec::new(), literals: crate::modular::literals(src) };
    if *p.peek() == Tok::Eof {
        return err("式が空です", 0);
    }
    let f = p.formula()?;
    if *p.peek() != Tok::Eof {
        return err("ここで式が終わるはずです（余分な文字があります）", p.pos());
    }
    crate::bound::family::finish(src);
    // ∀・∃ や ∧ の中の $1+2+\cdots+n$ も Σ に（1 行の等式と同じ読み）。読めない … は、そのまま残す
    let f = if p.toks.iter().any(|t| t.tok == Tok::Ellipsis) {
        f.rewrite_exprs(&|e| Some(crate::ellipsis::resolve(e.clone()).unwrap_or_else(|_| e.clone())))
    } else {
        f
    };
    let f = if crate::bound::only_bound_i(&p.toks, &p.bound) { f } else { principal_roots_formula(f) };
    // 条件「Σ … が収束」を、|z| < R などの条件に（文書 33 の TS4）
    let f = crate::views::disc::condition::settle(&f).unwrap_or(f);
    if crate::views::disc::condition::raw() {
        return Ok(f);
    }
    // 複素数の集合 {z ∈ ℂ ∣ …} は、複素平面の点の集合に（文書 26 の SN19）
    if crate::views::complex_sets::as_written() {
        return Ok(f);
    }
    let f = crate::views::complex_sets::lift(&f).unwrap_or(f);
    // 影の定義 {(x, y) ∣ ∃u ∃v (x + iu)² + (y + iv)² = 1} の ∃ は、消した式に
    Ok(crate::complex_shadow::quantified::lift(&f).unwrap_or(f))
}

/// 集合の式を 1 つ読む（∈ の右と同じ書き方。集合の包含の主張の両辺。文書 21 の RD14）
pub fn parse_set(src: &str, names: &[String]) -> Result<SetE, ParseError> {
    crate::bound::family::begin();
    let mut toks = tokenize(src)?;
    let bound = crate::bound::scopes(&mut toks);
    let mut p = Parser { toks, i: 0, names, rels: crate::expand::relation_names(), cfrac_dots: Vec::new(), bound, values_at: Vec::new(), literals: crate::modular::literals(src) };
    if *p.peek() == Tok::Eof {
        return err("式が空です", 0);
    }
    let s = p.set_expr()?;
    if *p.peek() != Tok::Eof {
        return err("ここで式が終わるはずです（余分な文字があります）", p.pos());
    }
    let s = crate::views::disc::condition::settle_set(&s).unwrap_or(s);
    if crate::views::disc::condition::raw() {
        return Ok(s);
    }
    if crate::views::complex_sets::as_written() {
        return Ok(s);
    }
    let s = crate::views::complex_sets::lift_set(&s).unwrap_or(s);
    Ok(crate::complex_shadow::quantified::lift_set(&s).unwrap_or(s))
}

/// 定義の行の左辺の形 `名前(変数, 変数, …) =` なら、(名前, 変数の並び)。字句だけで決める
/// （構文木にすると `f(x)` と `f x` の区別が付かないため）。変数の名前が重なっていれば None
pub fn definition_head(src: &str) -> Option<(String, Vec<String>)> {
    let toks = tokenize(src).ok()?;
    let name = match &toks.first()?.tok {
        Tok::Var(name) => name.clone(),
        // ψ(x) = …（字句では digamma の名前 psi・ψ）は、波動関数などの定義（#333。定義が無ければ ψ は digamma のまま）
        Tok::Func(Func::Digamma) if src.trim_start().starts_with(['p', 'ψ']) => PSI.to_string(),
        _ => return None,
    };
    let name = &name;
    if toks.get(1)?.tok != Tok::LParen {
        return None;
    }
    let mut args: Vec<String> = Vec::new();
    let mut k = 2;
    loop {
        let Tok::Var(a) = &toks.get(k)?.tok else { return None };
        if args.contains(a) || a == name {
            return None;
        }
        args.push(a.clone());
        match &toks.get(k + 1)?.tok {
            Tok::Comma => k += 2,
            Tok::RParen => break,
            _ => return None,
        }
    }
    if toks.get(k + 2)?.tok != Tok::Rel(Rel::Eq) {
        return None;
    }
    // 命令の値の等式 `{perm}(A)=10`: 右辺に引数の文字が無ければ、命令と同じ名前の関数を決める行でなく、値を確かめる主張
    if crate::views::named(name) && !toks[k + 3..].iter().any(|t| matches!(&t.tok, Tok::Var(v) if args.contains(v))) {
        return None;
    }
    Some((name.clone(), args))
}

#[cfg(test)]
mod tests {
    #[test]
    fn function_with_numeric_coefficient_argument() {
        // sin 2t = sin(2t)（三葉結び目・ローマ曲面のテスト表の式。LaTeX の \sin2t がこの形で届く）
        assert_eq!(parse("sin 2t").unwrap(), parse("sin(2t)").unwrap());
        assert_eq!(parse("sin 2pi x").unwrap(), parse("sin(2 pi x)").unwrap());
        assert_eq!(parse("cos 3x^2").unwrap(), parse("cos(3 x^2)").unwrap());
        assert_eq!(parse("sin t + 2 sin 2t").unwrap(), parse("sin(t) + 2 sin(2t)").unwrap());
        // 続けて書いた文字は全部が引数、数だけなら数だけ
        assert_eq!(parse("sin x y").unwrap(), parse("sin(x y)").unwrap());
        assert_eq!(parse("sin 2").unwrap(), parse("sin(2)").unwrap());
        assert_eq!(parse("sin 2 cos x").unwrap(), parse("sin(2) cos(x)").unwrap());
        assert_eq!(parse("sin 2t y").unwrap(), parse("sin(2t y)").unwrap());
    }
    #[test]
    fn max_min_with_many_arguments_nest() {
        // max(a, b, c) = max(a, max(b, c))（計画 12 章の表の S-11: max(|x|, |y|, |z|) = 1）
        assert_eq!(parse("max(a, b, c)").unwrap(), parse("max(a, max(b, c))").unwrap());
        assert_eq!(parse("min(a, b, c, d)").unwrap(), parse("min(a, min(b, min(c, d)))").unwrap());
        assert!(parse("max(a)").is_err());
    }
    use super::*;

    fn var(s: &str) -> Box<Expr> {
        Box::new(Expr::Var(s.into()))
    }

    #[test]
    fn implicit_multiplication() {
        assert_eq!(
            parse("xy").unwrap(),
            Expr::Bin(BinOp::Mul, var("x"), var("y"))
        );
        assert_eq!(
            parse("2x").unwrap(),
            Expr::Bin(BinOp::Mul, Box::new(Expr::Num(2.0)), var("x"))
        );
    }

    #[test]
    fn neg_power_precedence() {
        // -x^2 = -(x^2)
        assert_eq!(
            parse("-x^2").unwrap(),
            Expr::Neg(Box::new(Expr::Bin(BinOp::Pow, var("x"), Box::new(Expr::Num(2.0)))))
        );
    }

    #[test]
    fn function_forms() {
        let a = parse("sin(x)").unwrap();
        assert_eq!(parse("sin x").unwrap(), a);
        assert_eq!(parse("sinx").unwrap(), a);
        assert!(matches!(parse("sinh(x)").unwrap(), Expr::Call(Func::Sinh, _)));
        assert!(matches!(parse("sin^2 x").unwrap(), Expr::Bin(BinOp::Pow, _, _)));
    }

    #[test]
    fn components_of_a_moving_w() {
        assert_eq!(parse("@forall(w∈[-∞,∞]×[-∞,∞]) w_1+w_2=w_2+w_1").map(|_| ()), parse("@forall(u∈[-∞,∞]×[-∞,∞]) u_1+u_2=u_2+u_1").map(|_| ()));
        let read = |t: &str| super::point_w(&t.chars().collect::<Vec<_>>());
        assert!(read("@forall(w∈[-∞,∞]×[-∞,∞]) w_1=0") && read("@exists(w∈ℝ^(3)) w_1=0"));
        assert!(!read("w_1+x=0") && !read("@forall(w∈ℝ) w_1=0") && !read("@forall(w∈(0,∞)) x^(2)×w_1=0"));
    }

    #[test]
    fn subscripts() {
        assert_eq!(parse("w_2").unwrap(), Expr::Var("w2".into()));
        assert_eq!(
            parse("2t_1x").unwrap(),
            Expr::Bin(
                BinOp::Mul,
                Box::new(Expr::Bin(BinOp::Mul, Box::new(Expr::Num(2.0)), var("t1"))),
                var("x")
            )
        );
        assert_eq!(parse("w_1").unwrap(), Expr::Var("w".into()));
        assert!(parse("x_").is_err());
        assert!(parse("sin_2").is_err());
    }

    #[test]
    fn notation_tokens() {
        // @sum は束縛する変数を持ち、中身は直後の項
        let e = parse("@sum(n, 1, 3) n^2 + 1").unwrap();
        let Expr::Bin(BinOp::Add, a, _) = e else { panic!("{e:?}") };
        assert!(matches!(*a, Expr::Binder { ref op, ref var, ref args, .. } if op == "sum" && var == "n" && args.len() == 2));
        // {名前} は 1 つの変数
        assert_eq!(parse("{alpha} x").unwrap(), Expr::Bin(BinOp::Mul, var("alpha"), var("x")));
        // 数字でない添字
        assert!(matches!(parse("a_(n+1)").unwrap(), Expr::Index { ref name, .. } if name == "a"));
        assert_eq!(parse("a_1").unwrap(), Expr::Var("a1".into()));
        // 行列
        assert!(matches!(parse("⟦1, 2; 3, 4⟧").unwrap(), Expr::Matrix { rows: 2, cols: 2, .. }));
        assert!(parse("⟦1, 2; 3⟧").is_err());
        // プライム
        assert_eq!(parse("x'").unwrap(), Expr::Prime { name: "x".into(), order: 1 });
        // 外積
        assert!(matches!(parse("a × b").unwrap(), Expr::Op { ref op, .. } if op == "cross"));
        assert!(parse("@nothing(x)").is_err());
    }

    #[test]
    fn defined_names_make_calls() {
        let names = vec!["f".to_string()];
        // 定義された名前なら呼び出し。f(x)^2 は呼び出しの 2 乗
        let e = parse_with("f(x)^2", &names).unwrap();
        let Expr::Bin(BinOp::Pow, a, _) = e else { panic!("{e:?}") };
        assert!(matches!(*a, Expr::Apply { ref name, primes: 0, ref args } if name == "f" && args.len() == 1));
        assert!(matches!(parse_with("f''(x)", &names).unwrap(), Expr::Apply { primes: 2, .. }));
        // 定義が無ければ今までどおり掛け算 f·x²
        assert_eq!(
            parse("f(x)^2").unwrap(),
            Expr::Bin(BinOp::Mul, var("f"), Box::new(Expr::Bin(BinOp::Pow, var("x"), Box::new(Expr::Num(2.0)))))
        );
    }

    #[test]
    fn definition_heads() {
        assert_eq!(definition_head("f(x) = x^2"), Some(("f".into(), vec!["x".into()])));
        assert_eq!(definition_head("g(x, y)=x y"), Some(("g".into(), vec!["x".into(), "y".into()])));
        assert_eq!(definition_head("f x = 1"), None);
        assert_eq!(definition_head("f(x, x) = 1"), None);
        assert_eq!(definition_head("f(2) = 1"), None);
        // ψ(x) = … は定義（#333）。digamma(x) = … は定義にしない
        assert_eq!(definition_head(" psi (x)=e^(-x^(2))"), Some(("psi".into(), vec!["x".into()])));
        assert_eq!(definition_head("ψ(x) = x"), Some(("psi".into(), vec!["x".into()])));
        assert_eq!(definition_head("digamma(x) = x"), None);
        // 引数の無い ψ は名前。ψ(x) はディガンマ関数のまま
        assert_eq!(parse("psi^(2)+psi*psi"), parse("q^(2)+q*q").map(|e| e.substitute(&|v| (v == "q").then(|| Expr::Var("psi".into())))));
        assert_eq!(parse("psi(x)"), parse("digamma(x)"));
        assert_eq!(parse("psi^(2)(x)"), parse("digamma^(2)(x)"));
        assert_eq!(definition_head("f(x) + 1 = 2"), None);
    }

    #[test]
    fn binder_scoping() {
        let e = parse("@sum(n, 1, 3) n x").unwrap();
        let mut vs = Vec::new();
        e.collect_vars(&mut vs);
        assert_eq!(vs, vec!["x".to_string()]);
        // 置き換えても、中身の束縛する変数は変わらない
        let s = e.substitute(&|v| (v == "n").then(|| Expr::Num(5.0)));
        assert_eq!(s, e);
    }

    #[test]
    fn existing_reads_unchanged() {
        // e^(int) は e^(i·n·t) のまま（int を名前にしない）
        let e = parse("e^(int)").unwrap();
        let Expr::Bin(BinOp::Pow, _, b) = e else { panic!() };
        let mut vs = Vec::new();
        b.collect_vars(&mut vs);
        assert_eq!(vs, vec!["n".to_string(), "t".to_string()]);
        // × は今までどおり（展開の段で掛け算に戻す）。· は掛け算
        assert_eq!(parse("x·y").unwrap(), Expr::Bin(BinOp::Mul, var("x"), var("y")));
    }

    /// 名前が多くても、重なりなし・出てきた順。中で束縛した名前は出さない
    #[test]
    fn many_names_keep_their_order() {
        let names: Vec<String> = (1..=60).map(|k| format!("v{}", k * 7 % 61)).collect();
        let sum = names.iter().chain(names.iter().rev()).fold(Expr::Num(0.0), |e, n| Expr::Bin(BinOp::Add, Box::new(e), Box::new(Expr::Var(n.clone()))));
        let whole = Expr::Bin(BinOp::Mul, Box::new(sum), Box::new(parse("@sum(k,1,9) k q").unwrap()));
        let mut got = vec!["v5".to_string()];
        whole.collect_vars(&mut got);
        let want: Vec<String> = std::iter::once("v5".to_string()).chain(names.into_iter().filter(|n| n != "v5")).chain(["q".to_string()]).collect();
        assert_eq!(got, want);
    }

    #[test]
    fn errors() {
        assert!(parse("").is_err());
        assert!(parse("(x+1").is_err());
        assert!(parse("x+").is_err());
        assert!(parse("x $ y").is_err());
    }
}
