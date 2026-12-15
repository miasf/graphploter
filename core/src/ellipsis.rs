//! 「…」の略記（計画 `docs/plan-ellipsis.md` = 文書 19）。
//!
//! … は「書いた項から規則を読み取り、明示の式に書き直す」略記。読み取りは式の形だけで決まるので、式を読んだ直後
//! （`parser::parse_with`・`parse_system_with` の最後）の [`resolve`] 1 か所にまとめる。
//!
//! EL1（このファイルの今の中身）: … の読み分け（2.2）と読み方の文の器（[`take_readings`]）だけ。
//! - リストの要素の … は今のまま（展開の段の `arithmetic_list` が等差に並べる。絵も文も変えない）
//! - 項の並び（`1+2+…+n`）・入れ子（`√(2+√(2+…))`）は、種類の分かる「まだ読めません」の誤り（EL2・EL3 で読む）
//! - 引数・組の並び（`f(x₁, …, xₙ)`）・行列の中は誤り（D3）。読み分けられないものは「くり返す形を 2 回以上」
//!
//! 読み方の文（「$a_k = \frac{1}{2^k}$（$k = 0, 1, 2, \dots$）」）は、読み取りに成功したとき [`record`] で残し、
//! 描く側（`lib.rs` の `plot`）が行を作った後に [`take_readings`] で取り出して `MeshResult::ellipsis_reading` にする。

use crate::parser::{BinOp, Expr};
use std::cell::RefCell;

/// … の種類（2.1・2.2）
#[derive(Debug, Clone, PartialEq)]
pub enum Shape {
    /// リストの要素 `[1, 2, …, 10]`
    List,
    /// 項の並び（和 `1+2+…+n`・積 `1·2·3⋯n`）
    Terms { product: bool },
    /// 入れ子（前置き `prefix` 段・周期 `period` 段。`progressive` は窓の数が周期ごとに違う C の形）
    Nest { prefix: usize, period: usize, progressive: bool },
    /// 連分数の記法 `[a₀; a₁, …]`（EL6）
    ContinuedFraction,
    /// 循環小数 `0.333…`（EL7）
    Decimal,
    /// 添字の慣習（`\prod_p` の p は素数。EL14・D22。… の読みではないが、同じ「読み方」の行に出す）
    Convention,
}

/// 読み取った規則の文（D7）
#[derive(Debug, Clone, PartialEq)]
pub struct Reading {
    pub shape: Shape,
    /// 説明の行に出す読み方の LaTeX（「a_k = \frac{1}{2^{k}}\ (k = 0, 1, 2, \dots)」「T = 1 + \frac{1}{T}（種 1）」）
    pub latex: String,
    /// 明示の書き方の LaTeX（⚙ の「明示の形に書き直す」。EL9）
    pub rewritten: String,
}

/// 読み方の文をためておく数の上限（描かない道（厳密値・定数の値）で取り出されないまま増え続けないように）
const MAX_READINGS: usize = 16;

thread_local! {
    /// 読み取った規則の文（[`take_readings`]）
    static READINGS: RefCell<Vec<Reading>> = const { RefCell::new(Vec::new()) };
}

/// 読み方の文を残す。同じ文は 1 回だけ（同じ行を何度も読み直すので）
pub fn record(reading: Reading) {
    READINGS.with(|r| {
        let mut r = r.borrow_mut();
        if r.iter().any(|x| x.latex == reading.latex) {
            return;
        }
        if r.len() >= MAX_READINGS {
            r.remove(0);
        }
        r.push(reading);
    });
}

/// これまでに読み取った規則の文を取り出す（空にする）。`exact::limit::take_notes` と同じ形
pub fn take_readings() -> Vec<Reading> {
    READINGS.with(|r| std::mem::take(&mut *r.borrow_mut()))
}

/// 説明の行に出す 1 行の LaTeX（読み方が 2 つ以上なら `\quad` で並べる）。無ければ空
pub fn reading_line(readings: &[Reading]) -> String {
    readings.iter().map(|r| r.latex.as_str()).collect::<Vec<_>>().join(r"\quad ")
}

/// [`resolve`] の誤り。`at` は何番目の … か（0 から。式の左から数えた順）
#[derive(Debug, Clone, PartialEq)]
pub struct Refusal {
    pub message: String,
    pub at: usize,
}

/// 循環小数（`0.333…`・`0.\overline{142857}`。EL7）は字句の段で分数にする
pub(crate) mod decimal;

const TERMS_NOT_YET: &str = "和の項の並び（1 + 2 + ⋯ + n）の … はまだ読めません（Σ で書いてください）";
const PRODUCT_NOT_YET: &str = "積の項の並び（1 · 2 · 3 ⋯ n）の … はまだ読めません（Π で書いてください）";
const NEST_NOT_YET: &str = "入れ子（√(2 + √(2 + ⋯)) など）の … はまだ読めません（漸化式の行と lim で書いてください）";
const ARGUMENTS: &str = "引数の並びの … は使えません（f(x₁, x₂, x₃) や組 (x₁, x₂, x₃) は、項を全部書いてください）";
const MATRIX: &str = "行列の中の … は使えません（成分を全部書いてください）";
const UNREADABLE: &str = "… の前に、くり返す形を 2 回以上書いてください";
const CROWDED: &str = "1 つの並びの中の … は 1 つにしてください";

/// … を含む式を、今の記法だけの式にする。… が無ければそのまま返す。
/// EL1 ではリストの要素の … だけを通し（展開の段が等差に並べる）、ほかは種類の分かる誤りにする
pub fn resolve(e: Expr) -> Result<Expr, Refusal> {
    let mut found = Vec::new();
    collect(&e, &mut Vec::new(), &mut found);
    if found.is_empty() {
        return Ok(e);
    }
    let kinds: Vec<(Kind, Option<*const Expr>)> = found.iter().map(|path| classify(path)).collect();
    // 同じ鎖に … が 2 つ（1 + ⋯ + n + ⋯）
    for (k, (_, chain)) in kinds.iter().enumerate() {
        if chain.is_some() && kinds[..k].iter().any(|(_, c)| c == chain) {
            return Err(Refusal { message: CROWDED.into(), at: k });
        }
    }
    for (k, (kind, _)) in kinds.iter().enumerate() {
        let message = match kind {
            Kind::List => continue,
            Kind::Terms { product: false } => TERMS_NOT_YET,
            Kind::Terms { product: true } => PRODUCT_NOT_YET,
            Kind::Nest { .. } => NEST_NOT_YET,
            Kind::Arguments => ARGUMENTS,
            Kind::Matrix => MATRIX,
            Kind::Unreadable => UNREADABLE,
        };
        return Err(Refusal { message: message.into(), at: k });
    }
    Ok(e)
}

/// 式の中の … の数
pub fn count(e: &Expr) -> usize {
    if is_ellipsis(e) {
        return 1;
    }
    children(e).into_iter().map(count).sum()
}

// ---------------------------------------------------------------- 読み分け（2.2）

/// 読み分けの結果（[`Shape`] の EL1 での形と、誤りにする種類）
#[derive(Debug, Clone, PartialEq)]
enum Kind {
    List,
    Terms { product: bool },
    // 前置き・周期・番号が進むかは EL3 が使う（EL1 では種類だけ）
    #[allow(dead_code)]
    Nest { prefix: usize, period: usize, progressive: bool },
    Arguments,
    Matrix,
    Unreadable,
}

/// 根から … までの道。(節, … の側の子の番号) の並び（最後が … の親）
type Path<'a> = Vec<(&'a Expr, usize)>;

fn is_ellipsis(e: &Expr) -> bool {
    matches!(e, Expr::Op { op, args } if op == "ellipsis" && args.is_empty())
}

/// 子の節（読み分けで道をたどる順）。条件（論理式）の中は見ない
fn children(e: &Expr) -> Vec<&Expr> {
    match e {
        Expr::Neg(a) => vec![a],
        Expr::Bin(_, a, b) => vec![a, b],
        Expr::Call(_, args) | Expr::Tuple(args) | Expr::List(args) | Expr::Apply { args, .. } | Expr::Op { args, .. } => args.iter().collect(),
        Expr::Matrix { items, .. } => items.iter().collect(),
        Expr::Index { index, .. } => vec![index],
        Expr::Binder { args, body, .. } => args.iter().chain(std::iter::once(&**body)).collect(),
        Expr::Num(_) | Expr::Const(_) | Expr::Var(_) | Expr::Prime { .. } | Expr::Cond(_) | Expr::Text(_) => Vec::new(),
    }
}

/// … のある所への道を、式の左から順に集める
fn collect<'a>(e: &'a Expr, path: &mut Path<'a>, out: &mut Vec<Path<'a>>) {
    if is_ellipsis(e) {
        out.push(path.clone());
        return;
    }
    for (i, c) in children(e).into_iter().enumerate() {
        path.push((e, i));
        collect(c, path, out);
        path.pop();
    }
}

/// 和の鎖（+・−）か積の鎖（×・÷）の節なら、積の鎖か
fn chain_family(e: &Expr) -> Option<bool> {
    match e {
        Expr::Bin(BinOp::Add | BinOp::Sub, ..) => Some(false),
        Expr::Bin(BinOp::Mul | BinOp::Div, ..) => Some(true),
        _ => None,
    }
}

/// 左結合の鎖を平らにした項の並び（`1+2+…+n` は [1, 2, …, n]）
fn flatten(e: &Expr, product: bool) -> Vec<&Expr> {
    match e {
        Expr::Bin(_, a, b) if chain_family(e) == Some(product) => {
            let mut v = flatten(a, product);
            v.push(b);
            v
        }
        _ => vec![e],
    }
}

/// 1 つの … の種類（2.2 の順）。同じ鎖の … を見分けるため、項の並びなら鎖の根も返す
fn classify(path: &Path<'_>) -> (Kind, Option<*const Expr>) {
    let Some(&(parent, hole)) = path.last() else { return (Kind::Unreadable, None) };
    // 1. リストの要素
    match parent {
        Expr::List(_) => return (Kind::List, None),
        Expr::Matrix { .. } => return (Kind::Matrix, None),
        Expr::Tuple(_) => return (Kind::Arguments, None),
        Expr::Call(_, args) | Expr::Apply { args, .. } | Expr::Op { args, .. } if args.len() >= 2 => return (Kind::Arguments, None),
        _ => {}
    }
    // 2. 同じ演算の平らな鎖の 1 項
    let mut nest_end = path.len();
    if let Some(product) = chain_family(parent) {
        let dots = children(parent)[hole];
        // 鎖の根: 左の子として上の同じ演算の節に入っている間、上へ
        let mut j = path.len() - 1;
        while j > 0 && path[j - 1].1 == 0 && chain_family(path[j - 1].0) == Some(product) {
            j -= 1;
        }
        let root = path[j].0;
        let terms = flatten(root, product);
        if let Some(at) = terms.iter().position(|t| std::ptr::eq(*t, dots)) {
            let (before, after) = (at, terms.len() - at - 1);
            // 前に 2 項以上・後ろに終わりの項・鎖が式全体なら項の並び。前に 1 項だけで入れ子の中にあるもの（√(2 + ⋯)）は入れ子の道の終わり
            if before >= 2 || (before >= 1 && (after >= 1 || j == 0)) {
                return (Kind::Terms { product }, Some(root as *const Expr));
            }
            // 前に項が無い（cos cos ⋯ x の「⋯ x」）: 後ろの項は種。入れ子の道は鎖の根の上まで
            if before == 0 {
                nest_end = j;
            }
        }
    }
    // 3. 入れ子: 道が周期的にくり返す
    match period(&path[..nest_end]) {
        Some((prefix, period, progressive)) => (Kind::Nest { prefix, period, progressive }, None),
        None => (Kind::Unreadable, None),
    }
}

/// 道（穴が 1 つの節の列）の周期（2.4）: 前置き q = 0〜2 段のあと、周期 p = 1〜4 の形が 2 回以上（最後の周期は途中で切れてよい）。
/// 形は数を窓（何の数でもよい）にして比べる。返すのは (q, p, 窓の数が周期ごとに違うか)
fn period(steps: &[(&Expr, usize)]) -> Option<(usize, usize, bool)> {
    let n = steps.len();
    for q in 0..=2 {
        for p in 1..=4 {
            if n < q + 2 * p {
                continue;
            }
            if (q + p..n).all(|i| same_step(steps[i], steps[i - p], false)) {
                let progressive = !(q + p..n).all(|i| same_step(steps[i], steps[i - p], true));
                return Some((q, p, progressive));
            }
        }
    }
    None
}

/// 穴の位置が同じで、穴でない子が同じ形の節か（`exact` なら数も同じ）
fn same_step(a: (&Expr, usize), b: (&Expr, usize), exact: bool) -> bool {
    if a.1 != b.1 || !same_head(a.0, b.0) {
        return false;
    }
    let (ca, cb) = (children(a.0), children(b.0));
    ca.len() == cb.len() && ca.iter().zip(&cb).enumerate().all(|(i, (x, y))| i == a.1 || same_shape(x, y, exact))
}

/// 同じ形か（数は `exact` のときだけ値も比べる）
fn same_shape(a: &Expr, b: &Expr, exact: bool) -> bool {
    match (a, b) {
        (Expr::Num(x), Expr::Num(y)) => !exact || x.to_bits() == y.to_bits(),
        (Expr::Cond(_), _) | (_, Expr::Cond(_)) => a == b,
        _ => {
            let (ca, cb) = (children(a), children(b));
            same_head(a, b) && ca.len() == cb.len() && ca.iter().zip(&cb).all(|(x, y)| same_shape(x, y, exact))
        }
    }
}

/// 節の種類と名前（子を除いた部分）が同じか
fn same_head(a: &Expr, b: &Expr) -> bool {
    match (a, b) {
        (Expr::Num(_), Expr::Num(_)) | (Expr::Neg(_), Expr::Neg(_)) | (Expr::Tuple(_), Expr::Tuple(_)) | (Expr::List(_), Expr::List(_)) => true,
        (Expr::Const(x), Expr::Const(y)) => x == y,
        (Expr::Var(x), Expr::Var(y)) => x == y,
        (Expr::Bin(x, ..), Expr::Bin(y, ..)) => x == y,
        (Expr::Call(x, _), Expr::Call(y, _)) => x == y,
        (Expr::Apply { name: x, primes: p, .. }, Expr::Apply { name: y, primes: q, .. }) => x == y && p == q,
        (Expr::Binder { op: x, var: v, .. }, Expr::Binder { op: y, var: w, .. }) => x == y && v == w,
        (Expr::Op { op: x, .. }, Expr::Op { op: y, .. }) => x == y,
        (Expr::Matrix { rows: r, cols: c, .. }, Expr::Matrix { rows: s, cols: d, .. }) => r == s && c == d,
        (Expr::Index { name: x, .. }, Expr::Index { name: y, .. }) => x == y,
        (Expr::Prime { .. }, Expr::Prime { .. }) | (Expr::Cond(_), Expr::Cond(_)) | (Expr::Text(_), Expr::Text(_)) => a == b,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::parse;

    fn kind(src: &str) -> Kind {
        // parse は resolve を通すので、読み分けは構文木から直接
        let e = crate::parser::parse_raw(src).unwrap();
        let mut found = Vec::new();
        collect(&e, &mut Vec::new(), &mut found);
        assert_eq!(found.len(), 1, "{src}");
        classify(&found[0]).0
    }

    #[test]
    fn classifies_by_place() {
        assert_eq!(kind("[1,2,…,10]"), Kind::List);
        for src in ["1+2+…+n", "1+((1)/(2))+((1)/(4))+…", "1-1+1-1+…", "1+…+n", "1+…", "x+x^(2)+…+x^(n)"] {
            assert_eq!(kind(src), Kind::Terms { product: false }, "{src}");
        }
        for src in ["((2)/(1))*((2)/(3))*((4)/(3))…", "((2)/(1))*((2)/(3))*((4)/(3))*…", "1*2*3…n", "cos ((x)/(2)) cos ((x)/(4)) cos ((x)/(8))…"] {
            assert_eq!(kind(src), Kind::Terms { product: true }, "{src}");
        }
        assert_eq!(kind("f(x_1,…,x_(n))"), Kind::Arguments);
        assert_eq!(kind("⟦1,…;3,4⟧"), Kind::Matrix);
        assert_eq!(kind("sqrt(2+…)"), Kind::Unreadable);
        assert_eq!(kind("1+((1)/(1+…))"), Kind::Unreadable);
    }

    #[test]
    fn classifies_nests() {
        let nest = |src: &str| match kind(src) {
            Kind::Nest { prefix, period, progressive } => (prefix, period, progressive),
            k => panic!("{src}: {k:?}"),
        };
        // B 自分に似た入れ子
        assert_eq!(nest("1+((1)/(1+((1)/(1+…))))"), (0, 2, false));
        assert_eq!(nest("sqrt(2)^(sqrt(2)^(sqrt(2)^(…)))"), (0, 1, false));
        assert_eq!(nest("sqrt(2+ sqrt(2+…))"), (0, 2, false));
        assert_eq!(nest("cos ( cos ( cos (…)))"), (0, 1, false));
        assert_eq!(nest("x^(x^(x^(…)))"), (0, 1, false));
        // … の後ろの式は種（cos cos ⋯ x）
        assert_eq!(nest("cos cos …x"), (0, 1, false));
        // C 番号が進む入れ子
        assert_eq!(nest("sqrt(1+2 sqrt(1+3 sqrt(1+…)))"), (0, 3, true));
        assert_eq!(nest("((1)/(1+((2)/(2+((3)/(3+…))))))"), (0, 2, true));
        assert_eq!(nest("sqrt(1+ sqrt(2+ sqrt(3+…)))"), (0, 2, true));
        assert_eq!(nest("1+((1^(2))/(2+((3^(2))/(2+((5^(2))/(2+…))))))"), (0, 2, true));
    }

    #[test]
    fn resolve_keeps_lists_and_refuses_the_rest() {
        let e = parse("[1,2,…,10]").unwrap();
        assert_eq!(count(&e), 1);
        assert_eq!(resolve(e.clone()), Ok(e));
        assert!(parse("1+2+…+n").unwrap_err().message.contains("和の項の並び"));
        assert!(parse("1*2*3…n").unwrap_err().message.contains("積の項の並び"));
        assert!(parse("sqrt(2+ sqrt(2+…))").unwrap_err().message.contains("入れ子"));
        assert!(parse("f(x_1,…,x_(n))").unwrap_err().message.contains("引数の並びの … は使えません"));
        assert!(parse("sqrt(2+…)").unwrap_err().message.contains("2 回以上"));
        // 同じ鎖に 2 つ（位置は 2 つ目の …）
        let e = parse("1+…+n+…").unwrap_err();
        assert!(e.message.contains("1 つにして"), "{e}");
        assert_eq!(e.pos, 6);
        // 小数のすぐ後ろ（循環小数。EL7 で分数の字句にする。くり返しの読めないものは誤り）
        assert_eq!(parse("0.333…"), parse("(1/3)"));
        assert_eq!(parse("0.333..."), parse("(1/3)"));
        assert!(parse("0.3…").unwrap_err().message.contains("くり返す桁"));
        // 誤りの位置は … の位置
        assert_eq!(parse("1+2+…+n").unwrap_err().pos, 4);
    }

    #[test]
    fn reading_container() {
        let _ = take_readings();
        assert_eq!(reading_line(&take_readings()), "");
        let r = |latex: &str| Reading { shape: Shape::Terms { product: false }, latex: latex.into(), rewritten: String::new() };
        record(r("a_k = k"));
        record(r("a_k = k"));
        record(r(r"T = 1 + \frac{1}{T}"));
        let got = take_readings();
        assert_eq!(got.len(), 2, "同じ文は 1 回だけ");
        assert_eq!(reading_line(&got), r"a_k = k\quad T = 1 + \frac{1}{T}");
        assert!(take_readings().is_empty(), "取り出したら空");
        // 上限を超えたら古いものから捨てる
        for k in 0..MAX_READINGS + 3 {
            record(r(&format!("a_k = {k}")));
        }
        let got = take_readings();
        assert_eq!(got.len(), MAX_READINGS);
        assert_eq!(got[0].latex, "a_k = 3");
    }
}
