//! 「…」の略記（計画 `docs/plan-ellipsis.md` = 文書 19）。
//!
//! … は「書いた項から規則を読み取り、明示の式に書き直す」略記。読み取りは式の形だけで決まるので、式を読んだ直後
//! （`parser::parse_with`・`parse_system_with` の最後）の [`resolve`] 1 か所にまとめる。
//!
//! - EL1: … の読み分け（2.2）と読み方の文の器（[`take_readings`]）。引数・組の並び（`f(x₁, …, xₙ)`）・行列の中は誤り（D3）。
//!   読み分けられないものは「くり返す形を 2 回以上」
//! - EL2: 項の並び（2.3）。和・積の鎖の書いた項を型（数の所を窓にした形）にそろえ、窓ごとの数の並びに族（[`fit`]）を当てて、
//!   一般項の式を作り、Σ・Π（`Expr::Binder`）に書き直す。リストの要素は展開の段が値を決めてから [`list_items`] で並べる
//!   （スライダーの値を使うので）。終わりの無いリストを 1 行に書いたら点 (k, a_k)（D10。[`infinite_list`]）
//! - EL3: 入れ子（2.4。[`nest`]）。周期・前置き・窓の族・種を読み、`@seqlim(m, ∞) #nest(…)` に書き直す（値は `crate::nest`）
//!
//! 読み方の文（「$a_k = \frac{1}{2^k}$（$k = 0, 1, 2, \ldots$）」）は、読み取りに成功したとき [`record`] で残し、
//! 描く側（`lib.rs` の `plot`）が行を作った後に [`take_readings`] で取り出して `MeshResult::ellipsis_reading` にする。
//! 推定の誤りは値がそれらしく見えて気づきにくいので、確かめの項の無い候補は使わず（D4）、決まらなければ推定しない（D6）。

mod fit;
mod nest;
pub(crate) mod show;

use crate::parser::{BinOp, Expr};
use fit::{Family, Index, Signs, Q};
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
    /// 入れ子の種の確かめの知らせ（D11。「種によって値が変わります」）
    Seed,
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

/// q-ポッホハマー記号 `(a;q)_n` を Π_{j=0}^{n-1}(1 − a q^j) に書き直す（文書 19 の EL16・D27。`n` が ∞ なら上の端も ∞）。
/// 添字の文字は a・q・n で使っていない最初のもの（j, k, l, m, …）。読み方の文を残す（値・図・厳密値は Π の道がそのまま出す）
pub(crate) fn q_pochhammer(a: Expr, q: Expr, n: Expr) -> Expr {
    let mut used = Vec::new();
    for e in [&a, &q, &n] {
        e.collect_vars(&mut used);
    }
    let var = ["j", "k", "l", "m", "r", "s"].iter().map(|v| v.to_string()).find(|v| !used.contains(v)).unwrap_or_else(|| "j_0".into());
    let v = Expr::Var(var.clone());
    let term = |a: &Expr, q: &Expr| {
        Expr::Bin(
            BinOp::Sub,
            Box::new(Expr::Num(1.0)),
            Box::new(Expr::Bin(BinOp::Mul, Box::new(a.clone()), Box::new(Expr::Bin(BinOp::Pow, Box::new(q.clone()), Box::new(v.clone()))))),
        )
    };
    let hi = match &n {
        Expr::Num(x) if x.is_infinite() => n.clone(),
        Expr::Num(x) => Expr::Num(x - 1.0),
        _ => Expr::Bin(BinOp::Sub, Box::new(n.clone()), Box::new(Expr::Num(1.0))),
    };
    let tex_term = show::tex(&term(&a, &q));
    record(Reading {
        shape: Shape::Convention,
        latex: format!(
            r"\left({};{}\right)_{{{}}}=\prod_{{{}=0}}^{{{}}}\left({}\right)",
            show::tex(&a),
            show::tex(&q),
            show::tex(&n),
            var,
            show::tex(&hi),
            tex_term.trim()
        ),
        rewritten: String::new(),
    });
    Expr::Binder { op: "prod".into(), var, args: vec![Expr::Num(0.0), hi], body: Box::new(term(&a, &q)) }
}

/// 数の書き方（文書 21 の RD5・D6）: ガウス記号 `@gauss(x)` = ⌊x⌋、小数部分 `@fracpart(x)` = x − ⌊x⌋、帯分数 `@mixed(a, b, c)` = a + b/c
/// （既約分数の字句と同じ形 `p/q`）、下降階乗 `@falling(n, r)` = (n)_r（RD4・D15）、
/// 指示関数の値 `@indicator(場合分け)`（文書 23 の ST1。中身のまま）。latex.ts が `[x]`・`\{x\}`・`2\frac13`・`(n)_r` から作る。読み方の行を残す（2.3）。
/// 名前は組み込みの関数と重ならない `@` の演算子なので、利用者の定義とは混ざらない（2.2 は latex.ts の読み分けの側）
pub(crate) fn number_notation(name: &str, mut args: Vec<Expr>) -> Result<Expr, String> {
    use crate::functions::Func;
    let floor = |x: &Expr| Expr::Call(Func::Floor, vec![x.clone()]);
    let reading = |latex: String| record(Reading { shape: Shape::Convention, latex, rewritten: String::new() });
    match (name, args.len()) {
        ("gauss", 1) => {
            let x = args.remove(0);
            let t = show::tex(&x);
            let t = t.trim();
            reading(format!(r"\left[{t}\right]\ \text{{をガウス記号}}\ \lfloor {t}\rfloor\ \text{{と読みました}}"));
            Ok(floor(&x))
        }
        ("fracpart", 1) => {
            let x = args.remove(0);
            let t = show::tex(&x);
            let t = t.trim();
            reading(fraction_part(t));
            Ok(Expr::Bin(BinOp::Sub, Box::new(x.clone()), Box::new(floor(&x))))
        }
        ("mixed", 3) => {
            let int = |e: &Expr| match e {
                Expr::Num(v) if v.fract() == 0.0 && *v >= 0.0 && *v < 1e15 => Some(*v as u64),
                _ => None,
            };
            let (Some(a), Some(b), Some(c)) = (int(&args[0]), int(&args[1]), int(&args[2])) else {
                return Err("帯分数は 2\\frac{1}{3} のように、整数と整数どうしの分数で書いてください".into());
            };
            if c == 0 {
                return Err("帯分数の分母が 0 です".into());
            }
            let r = dashu::rational::RBig::from_parts(dashu::integer::IBig::from(a * c + b), dashu::integer::UBig::from(c));
            let (p, q) = (r.numerator().to_string(), r.denominator().to_string());
            let value = if q == "1" { p.clone() } else { format!(r"\frac{{{p}}}{{{q}}}") };
            reading(format!(r"{a}\frac{{{b}}}{{{c}}}\ \text{{を帯分数}}\ {value}\ \text{{と読みました}}"));
            let p: f64 = p.parse().unwrap_or(f64::NAN);
            let q: f64 = q.parse().unwrap_or(f64::NAN);
            Ok(if q == 1.0 { Expr::Num(p) } else { Expr::Bin(BinOp::Div, Box::new(Expr::Num(p)), Box::new(Expr::Num(q))) })
        }
        // 下降階乗 (n)_r = n(n−1)⋯(n−r+1) = pochhammer(n − r + 1, r)（文書 21 の RD4・D15。上昇階乗は pochhammer(a, n) と書く）
        ("falling", 2) => {
            let r = args.pop().unwrap_or(Expr::Num(0.0));
            let n = args.pop().unwrap_or(Expr::Num(0.0));
            let (tn, tr) = (show::tex(&n), show::tex(&r));
            let (tn, tr) = (tn.trim(), tr.trim());
            reading(format!(r"\left({tn}\right)_{{{tr}}}\ \text{{を下降階乗}}\ {tn}({tn}-1)\cdots({tn}-{tr}+1)\ \text{{と読みました}}"));
            let start = Expr::Bin(BinOp::Add, Box::new(Expr::Bin(BinOp::Sub, Box::new(n), Box::new(r.clone()))), Box::new(Expr::Num(1.0)));
            Ok(Expr::Call(Func::Pochhammer, vec![start, r]))
        }
        // 指示関数の値（文書 23 の ST1・D8）: 中身（latex.ts が作った場合分け「S に入れば 1、それ以外 0」）のまま。読み方の行を残す
        ("indicator", 1) => {
            reading(r"\mathbf{1}_S(x)\ \text{は}\ x\ \text{が}\ S\ \text{に入れば}\ 1\text{、入らなければ}\ 0".into());
            Ok(args.remove(0))
        }
        // アイバーソンの括弧 [φ]（mi1）: 指示関数と同じ場合分け
        ("iverson", 1) => {
            reading(r"\left[\varphi\right]\ \text{は、条件}\ \varphi\ \text{が成り立てば}\ 1\text{、成り立たなければ}\ 0".into());
            Ok(args.remove(0))
        }
        _ => Err(format!("@{name} の引数の数が違います")),
    }
}

/// 小数部分の読み方の文
fn fraction_part(t: &str) -> String {
    format!(r"\{{{t}\}}\ \text{{を小数部分}}\ {t}-\lfloor {t}\rfloor\ \text{{と読みました}}")
}

/// `\{x\}` を要素 1 つの集合と読んだので、ほかの読み方を試したときの「小数部分と読みました」を消す（文書 34 の NS2）
pub(crate) fn not_a_fraction_part(x: &Expr) {
    let text = fraction_part(show::tex(x).trim());
    READINGS.with(|r| r.borrow_mut().retain(|r| r.latex != text));
}

/// 読み方の文をためておく数の上限（描かない道（厳密値・定数の値）で取り出されないまま増え続けないように）
const MAX_READINGS: usize = 16;

thread_local! {
    /// 読み取った規則の文（[`take_readings`]）
    static READINGS: RefCell<Vec<Reading>> = const { RefCell::new(Vec::new()) };
}

thread_local! {
    static LAST_REWRITTEN: RefCell<String> = const { RefCell::new(String::new()) };
}

thread_local! {
    /// D6: 読み方が 1 つに決まらないときの候補（ボタンの文と明示の書き方の組。[`take_candidates`]）
    static CANDIDATES: RefCell<Vec<(String, String)>> = const { RefCell::new(Vec::new()) };
}

/// D6 の候補を残す（同じ文は 1 回だけ）
fn record_candidate(label: String, rewritten: String) {
    CANDIDATES.with(|c| {
        let mut c = c.borrow_mut();
        if !c.iter().any(|(l, _)| *l == label) {
            c.push((label, rewritten));
        }
    });
}

/// 直前に「規則が 1 つに決まりません」になった読み方の候補（ボタンの文, 明示の書き方）を取り出す（空にする。文書 19 の EL9）
pub fn take_candidates() -> Vec<(String, String)> {
    CANDIDATES.with(|c| std::mem::take(&mut *c.borrow_mut()))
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

/// 記法の読み方の文（文書 21 の 2.3。添字の付いた特殊関数 `T_7(x)` をチェビシェフ多項式と読んだ、など）を、… の読み方と同じ「読み方:」の行に残す
pub(crate) fn record_note(latex: String) {
    record(Reading { shape: Shape::Convention, latex, rewritten: String::new() });
}

/// [`take_readings`] で取り出した文を戻す（間にたまった文は捨てる。図のためだけの計算の読み方を、行に出さないように）
pub(crate) fn put_back(all: Vec<Reading>) {
    READINGS.with(|r| *r.borrow_mut() = all);
}

/// 式の LaTeX（読み方の文に入れる）
pub(crate) fn tex_of(e: &Expr) -> String {
    show::tex(e)
}

/// 読み方の行のうち、`word` を含むものを捨てる（別の意味に読んだ行。時間発展の $(F(u))_x$ は下降階乗でなく微分）
pub(crate) fn forget_readings(word: &str) {
    READINGS.with(|r| r.borrow_mut().retain(|x| !x.latex.contains(word)));
}

/// これまでに読み取った規則の文を取り出す（空にする）。`exact::limit::take_notes` と同じ形
/// 取り出した読み方が 1 つで、行（の片側）をまるごと置き換えられる明示の書き方があれば、それ（EL9。[`last_rewritten`]）
pub fn take_readings() -> Vec<Reading> {
    let out = READINGS.with(|r| std::mem::take(&mut *r.borrow_mut()));
    let rewritten = match out.as_slice() {
        [only] => only.rewritten.clone(),
        _ => String::new(),
    };
    LAST_REWRITTEN.with(|l| *l.borrow_mut() = rewritten);
    out
}

/// 直前の [`take_readings`] の、行をまるごと置き換える明示の書き方（LaTeX。複数行は改行で区切る）。無ければ空。
/// 画面の「明示の形に書き直す」ボタン（文書 19 の D7）が使う
pub fn last_rewritten() -> String {
    LAST_REWRITTEN.with(|l| l.borrow().clone())
}

/// 行の（片側の）式がまるごと 1 つの … の書き直しでないとき、`from` 番目からの読み方の「明示の形」を空にする
/// （一部だけの書き直しを行に当てると、まわりの式が消えてしまうので。EL9 のボタンを出さない）
fn keep_rewritten_if(whole: bool, from: usize) {
    if !whole {
        READINGS.with(|r| r.borrow_mut().iter_mut().skip(from).for_each(|x| x.rewritten.clear()));
    }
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

/// 連分数の記法 `[a₀; a₁, …]`（EL6）は、構文の段（`parser.rs`）で今の記法の式にする
pub(crate) mod cfrac;

const ARGUMENTS: &str = "引数の並びの … は使えません（項の数か規則が決まらない並びです。f(x₁, x₂, x₃) や組 (x₁, x₂, x₃) のように、項をすべて書いてください）";
const MATRIX: &str = "行列の中の … は使えません（成分をすべて書いてください）";
const UNREADABLE: &str = "… の前に、くり返す形を 2 回以上書いてください";
const CROWDED: &str = "1 つの並びの中の … は 1 つにしてください";

/// … を含む式を、今の記法だけの式にする。… が無ければそのまま返す。
/// リストの要素の … は通し（展開の段が値を決めてから [`list_items`] で並べる）、項の並びは Σ・Π に書き直す（EL2）。
/// 入れ子は数列の極限 `@seqlim(m, ∞) #nest(…)` に書き直す（EL3）。ほかは種類の分かる誤りにする
pub fn resolve(e: Expr) -> Result<Expr, Refusal> {
    let mut found = Vec::new();
    collect(&e, &mut Vec::new(), &mut found);
    if found.is_empty() {
        return Ok(e);
    }
    CANDIDATES.with(|c| c.borrow_mut().clear());
    let from = READINGS.with(|r| r.borrow().len());
    let kinds: Vec<(Kind, Option<*const Expr>)> = found.iter().map(|path| classify(path)).collect();
    // 同じ鎖に … が 2 つ（1 + ⋯ + n + ⋯）
    for (k, (_, chain)) in kinds.iter().enumerate() {
        if chain.is_some() && kinds[..k].iter().any(|(_, c)| c == chain) {
            return Err(Refusal { message: CROWDED.into(), at: k });
        }
    }
    let mut roots: Vec<(*const Expr, usize)> = Vec::new();
    let mut nests: Vec<usize> = Vec::new();
    for (k, (kind, root)) in kinds.iter().enumerate() {
        let message = match kind {
            Kind::List => continue,
            Kind::Terms { .. } => {
                if let Some(r) = root {
                    roots.push((*r, k));
                }
                continue;
            }
            Kind::Nest { .. } => {
                nests.push(k);
                continue;
            }
            Kind::Short => nest::SHORT,
            Kind::Arguments => ARGUMENTS,
            Kind::Matrix => MATRIX,
            Kind::Unreadable => UNREADABLE,
        };
        return Err(Refusal { message: message.into(), at: k });
    }
    // 入れ子を先に書き直し（入れ子の … は消える）、残りの … を読み直す。誤りの位置は元の … の番号に戻す
    if !nests.is_empty() {
        let mut swaps: Vec<(*const Expr, Expr)> = Vec::new();
        for &k in &nests {
            let path = &found[k];
            let end = match kinds[k].0 {
                Kind::Nest { end, .. } => end,
                _ => path.len(),
            };
            let (node, to) = nest::read(path, end).map_err(|message| Refusal { message, at: k })?;
            swaps.push((node, to));
        }
        keep_rewritten_if(found.len() == 1 && swaps.len() == 1 && std::ptr::eq(swaps[0].0, &e), from);
        let out = e.rewrite(&|node| swaps.iter().find(|(at, _)| std::ptr::eq(*at, node)).map(|(_, to)| to.clone()));
        let rest: Vec<usize> = (0..found.len()).filter(|k| !nests.contains(k)).collect();
        return resolve(out).map_err(|r| Refusal { at: rest.get(r.at).copied().unwrap_or(r.at), ..r });
    }
    if roots.is_empty() {
        return Ok(e);
    }
    let result = rewrite_chains(&e, &roots);
    let whole = found.len() == 1 && roots.len() == 1 && std::ptr::eq(roots[0].0, &e);
    keep_rewritten_if(whole, from);
    // D6 の候補のボタンも、まるごとの鎖のときだけ（一部だけを置き換えると、まわりの式が消える）
    if !whole {
        CANDIDATES.with(|c| c.borrow_mut().clear());
    }
    result
}

/// 項の並びの鎖（根の節の場所と、何番目の … か）を Σ・Π に書き直す。項の中の鎖（`1 + (1 + 2 + ⋯ + n) + ⋯`）を先に
fn rewrite_chains(e: &Expr, roots: &[(*const Expr, usize)]) -> Result<Expr, Refusal> {
    let failed: RefCell<Option<Refusal>> = RefCell::new(None);
    let out = e.rewrite(&|node| {
        let &(_, at) = roots.iter().find(|(r, _)| std::ptr::eq(*r, node))?;
        if failed.borrow().is_some() {
            return Some(node.clone());
        }
        match terms_chain(node, roots, at) {
            Ok(x) => Some(x),
            Err(r) => {
                *failed.borrow_mut() = Some(r);
                Some(node.clone())
            }
        }
    });
    match failed.into_inner() {
        Some(r) => Err(r),
        None => Ok(out),
    }
}

// ---------------------------------------------------------------- 項の並び（2.3。EL2）

/// 和の鎖の 1 項（符号つき）。積の鎖は符号がいつも +
#[derive(Clone, Debug)]
struct Item {
    sign: i8,
    expr: Expr,
}

/// 平らにした鎖（2.7 の下書きの `Chain`）
#[derive(Clone, Debug)]
struct Chain {
    product: bool,
    /// … の前の項
    terms: Vec<Item>,
    /// … の前の符号（D8 の確かめ。積は +）
    dots_sign: i8,
    /// 終わりの項
    end: Option<Item>,
    /// 終わりの項の後ろの項（Σ の外に足す・掛ける）
    after: Vec<Item>,
}

/// 左結合の鎖の背骨（`1 − 2 + 3` は [(+, 1), (−, 2), (+, 3)]）。積の鎖の ÷ は (−, 割る数)。
/// 分数の項（\frac{2}{1}）も ÷ の節なので、÷ は左に … があるとき（`(1·2·⋯·n)/2` の /2）と、左が積のとき（`1·2/3·4⋯` の /3。誤りにする）だけ鎖に数える
fn spine(e: &Expr, product: bool, out: &mut Vec<(i8, *const Expr)>) {
    match e {
        Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) if !product => {
            spine(a, product, out);
            out.push((if *op == BinOp::Add { 1 } else { -1 }, &**b));
        }
        Expr::Bin(BinOp::Mul, a, b) if product => {
            spine(a, product, out);
            out.push((1, &**b));
        }
        Expr::Bin(BinOp::Div, a, b) if product && (count(a) > 0 || matches!(**a, Expr::Bin(BinOp::Mul, ..))) => {
            spine(a, product, out);
            out.push((-1, &**b));
        }
        _ => out.push((1, e)),
    }
}

/// 鎖の根 `node` を Σ・Π に書き直す（`at` は何番目の … か）
fn terms_chain(node: &Expr, roots: &[(*const Expr, usize)], at: usize) -> Result<Expr, Refusal> {
    let refuse = |message: String| Refusal { message, at };
    let product = matches!(node, Expr::Bin(BinOp::Mul | BinOp::Div, ..));
    let mut raw = Vec::new();
    spine(node, product, &mut raw);
    let mut items = Vec::new();
    let mut dots = None;
    for (k, (sign, ptr)) in raw.into_iter().enumerate() {
        // SAFETY: `spine` は `node` の中の節を指す（`node` はこの関数の間ずっと生きている）
        let e: &Expr = unsafe { &*ptr };
        // 鎖に分けられない商 1/⋯ は、自分が 1 つの項になる（前は、同じ節を書き直し続けて落ちた）
        if std::ptr::eq(e, node) {
            return Err(refuse(UNREADABLE.into()));
        }
        if is_ellipsis(e) {
            dots = Some((k, sign));
            items.push(Item { sign, expr: e.clone() });
            continue;
        }
        if product && sign < 0 && dots.is_none_or(|(d, _)| k <= d + 1) {
            return Err(refuse("積の並びの中の ÷ は使えません（分数は \\frac{a}{b} で 1 つの項にしてください）".into()));
        }
        // 項の中の鎖を先に書き直す
        let mut expr = rewrite_chains(e, roots)?;
        let mut sign = sign;
        while let (false, Expr::Neg(inner)) = (product, &expr) {
            sign = -sign;
            expr = (**inner).clone();
        }
        items.push(Item { sign, expr });
    }
    let Some((d, dots_sign)) = dots else { return Err(refuse(UNREADABLE.into())) };
    let mut terms: Vec<Item> = items[..d].to_vec();
    let mut end = items.get(d + 1).cloned();
    let after = items.get(d + 2..).map(<[Item]>::to_vec).unwrap_or_default();
    normalize_indices(&mut terms, &mut end);
    let chain = Chain { product, terms, dots_sign, end, after };
    let built = infer(&chain).map_err(refuse)?;
    record(built.reading.clone());
    let mut out = built.expr;
    for it in &chain.after {
        out = if product && it.sign < 0 {
            Expr::Bin(BinOp::Div, Box::new(out), Box::new(it.expr.clone()))
        } else if product {
            Expr::Bin(BinOp::Mul, Box::new(out), Box::new(it.expr.clone()))
        } else if it.sign < 0 {
            Expr::Bin(BinOp::Sub, Box::new(out), Box::new(it.expr.clone()))
        } else {
            Expr::Bin(BinOp::Add, Box::new(out), Box::new(it.expr.clone()))
        };
    }
    Ok(out)
}

/// 添字の書き方をそろえる: `a_1`（変数 a1）と `a_(n)`（添字の節）が並ぶなら、a1 を a_(1) にする（2.3 の 1）。
/// 数列 a が定義されていれば、a1・a2 だけの並びも
fn normalize_indices(terms: &mut [Item], end: &mut Option<Item>) {
    let found: RefCell<Vec<String>> = RefCell::new(Vec::new());
    let seen = |e: &Expr| {
        e.rewrite(&|n| {
            if let Expr::Index { name, .. } = n {
                let mut f = found.borrow_mut();
                if !f.contains(name) {
                    f.push(name.clone());
                }
            }
            None
        });
    };
    for t in terms.iter() {
        seen(&t.expr);
    }
    if let Some(e) = end.as_ref() {
        seen(&e.expr);
    }
    let names = found.into_inner();
    let fix = |e: &Expr| {
        e.rewrite(&|n| {
            let Expr::Var(v) = n else { return None };
            let (base, k) = split_digits(v)?;
            (names.iter().any(|x| x == base) || crate::expand::seq_def(base).is_some())
                .then(|| Expr::Index { name: base.to_string(), index: Box::new(Expr::Num(k as f64)) })
        })
    };
    for t in terms.iter_mut() {
        t.expr = fix(&t.expr);
    }
    if let Some(e) = end.as_mut() {
        e.expr = fix(&e.expr);
    }
}

/// 名前を文字と数字に分ける（a12 → (a, 12)）
fn split_digits(name: &str) -> Option<(&str, i64)> {
    let cut = name.find(|c: char| c.is_ascii_digit())?;
    let (base, digits) = name.split_at(cut);
    if base.is_empty() || !base.chars().all(char::is_alphabetic) || !digits.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    Some((base, digits.parse().ok()?))
}

/// 窓の値（数か、終わりの項でだけ許す式）
#[derive(Clone, Debug)]
enum Bind {
    Num(f64),
    Sym(Expr),
}

fn same_bind(a: &Bind, b: &Bind) -> bool {
    match (a, b) {
        (Bind::Num(x), Bind::Num(y)) => close(*x, *y),
        (Bind::Sym(x), Bind::Sym(y)) => x == y,
        _ => false,
    }
}

fn close(x: f64, y: f64) -> bool {
    x == y || (x - y).abs() <= 1e-12 * x.abs().max(y.abs())
}

/// 窓の名前（#w0, #w1, …）の番号
fn window_id(name: &str) -> Option<usize> {
    name.strip_prefix("#w")?.parse().ok()
}

fn as_window(e: &Expr) -> Option<usize> {
    match e {
        Expr::Var(n) => window_id(n),
        _ => None,
    }
}

fn has_window(e: &Expr) -> bool {
    let mut vars = Vec::new();
    e.collect_vars(&mut vars);
    vars.iter().any(|v| window_id(v).is_some())
}

/// 数だけの式の値（実数で有限なときだけ）
fn const_value(e: &Expr) -> Option<f64> {
    // 四則と整数のべきだけの式は、コンパイルせずに（項 20 個の読み取りを 1 ms 以内に）
    fn quick(e: &Expr) -> Option<f64> {
        match e {
            Expr::Num(v) => Some(*v),
            Expr::Neg(a) => quick(a).map(|v| -v),
            Expr::Bin(op, a, b) => {
                let (x, y) = (quick(a)?, quick(b)?);
                match op {
                    BinOp::Add => Some(x + y),
                    BinOp::Sub => Some(x - y),
                    BinOp::Mul => Some(x * y),
                    BinOp::Div => Some(x / y),
                    BinOp::Pow if y.fract() == 0.0 && y.abs() <= 64.0 => Some(x.powi(y as i32)),
                    _ => None,
                }
            }
            _ => None,
        }
    }
    if let Some(v) = quick(e) {
        return v.is_finite().then_some(v);
    }
    let prog = crate::eval::Program::compile(e, &[]).ok()?;
    let mut out = [0.0];
    prog.eval_batch_real(&[], &mut out);
    out[0].is_finite().then_some(out[0])
}

/// 窓 i に、項の中の式 x を入れる（数の式なら値。`symbolic` なら文字の式も）
fn bind(w: &mut [Option<Bind>], i: usize, x: &Expr, symbolic: bool) -> bool {
    let b = if fit::is_constant(x) {
        match const_value(x) {
            Some(v) => Bind::Num(v),
            None => return false,
        }
    } else if symbolic {
        Bind::Sym(x.clone())
    } else {
        return false;
    };
    match &w[i] {
        None => {
            w[i] = Some(b);
            true
        }
        Some(old) => same_bind(old, &b),
    }
}

fn bind_num(w: &mut [Option<Bind>], i: usize, v: f64) -> bool {
    bind(w, i, &Expr::Num(v), false)
}

/// 型 `t`（窓は #w0…）と項 `x` を照らし合わせて、窓の値を `w` に集める（2.3 の 1）。
/// 形が違っても、型の掛ける数・割る数・指数が窓なら 1 を入れて合わせる（x は 1·x、x/1、x¹。x^0 = 1 も）
fn unify(t: &Expr, x: &Expr, w: &mut Vec<Option<Bind>>, symbolic: bool) -> bool {
    if let Some(i) = as_window(t) {
        return bind(w, i, x, symbolic);
    }
    // 窓の無い数の式（定数の窓を戻した型）は値で比べる
    if fit::is_constant(t) && fit::is_constant(x) {
        return matches!((const_value(t), const_value(x)), (Some(a), Some(b)) if close(a, b));
    }
    let save = w.clone();
    if same_head(t, x) {
        let (ct, cx) = (children(t), children(x));
        if ct.len() == cx.len() && ct.iter().zip(&cx).all(|(a, b)| unify(a, b, w, symbolic)) {
            return true;
        }
        *w = save.clone();
    }
    let attempt = |w: &mut Vec<Option<Bind>>, i: usize, v: f64, rest: Option<&Expr>| -> bool {
        let ok = bind_num(w, i, v) && rest.is_none_or(|r| unify(r, x, w, symbolic));
        if !ok {
            *w = save.clone();
        }
        ok
    };
    match t {
        Expr::Bin(BinOp::Mul, a, b) => {
            if let Some(i) = as_window(a) {
                if attempt(w, i, 1.0, Some(b)) {
                    return true;
                }
            }
            if let Some(i) = as_window(b) {
                if attempt(w, i, 1.0, Some(a)) {
                    return true;
                }
            }
        }
        Expr::Bin(BinOp::Div, a, b) => {
            if let Some(i) = as_window(b) {
                if attempt(w, i, 1.0, Some(a)) {
                    return true;
                }
            }
        }
        Expr::Bin(BinOp::Pow, a, b) => {
            if let Some(i) = as_window(b) {
                if attempt(w, i, 1.0, Some(a)) {
                    return true;
                }
                if matches!(x, Expr::Num(v) if *v == 1.0) && !has_window(a) && attempt(w, i, 0.0, None) {
                    return true;
                }
            }
        }
        _ => {}
    }
    false
}

/// 型（数の所を窓 #w0, #w1, … にした式）と、窓のもとの式
#[derive(Clone, Debug)]
struct Template {
    expr: Expr,
    originals: Vec<Expr>,
}

/// 項 `r` の型。`collapsed` なら数だけの部分木を 1 つの窓に（x^{1/2} の指数 1/2・項全体が数なら値の並び）、
/// そうでなければ数の字句（と −数）ごとに窓に（\frac{1}{1·2} の 1 と 2）
fn template_of(r: &Expr, collapsed: bool) -> Template {
    let originals = RefCell::new(Vec::new());
    let expr = r.rewrite(&|node| {
        let leaf = if collapsed {
            fit::is_constant(node)
        } else {
            matches!(node, Expr::Num(_)) || matches!(node, Expr::Neg(a) if matches!(**a, Expr::Num(_)))
        };
        if !leaf {
            return None;
        }
        let mut o = originals.borrow_mut();
        o.push(node.clone());
        Some(Expr::Var(format!("#w{}", o.len() - 1)))
    });
    Template { expr, originals: originals.into_inner() }
}

/// 読み取った規則（型・窓ごとの族・符号）
#[derive(Clone, Debug)]
struct Rule {
    /// 型（窓 #w0…）
    template: Expr,
    /// 窓ごとの族（値が変わらない窓は、もとの式の [`Win::Fixed`]）
    windows: Vec<Win>,
    signs: Signs,
    /// 先頭から、型に合わず式の値で確かめた項の数
    checked: usize,
}

#[derive(Clone, Debug)]
enum Win {
    Fixed(Expr),
    Fam(Family),
}

impl Rule {
    /// 番号 j = a·v + b の項の大きさ（符号を除いた式）
    fn magnitude(&self, at: Index, v: &Expr) -> Expr {
        let subs: Vec<Expr> = self
            .windows
            .iter()
            .map(|w| match w {
                Win::Fixed(e) => e.clone(),
                Win::Fam(f) => f.expr(at, v),
            })
            .collect();
        tidy(self.template.substitute(&|name| window_id(name).map(|i| subs[i].clone())))
    }

    /// 番号 j = a·v + b の項（符号つき）
    fn term(&self, at: Index, v: &Expr) -> Expr {
        let m = self.magnitude(at, v);
        match self.signs.expr(at, v) {
            None => m,
            Some(s) => signed(s, m),
        }
    }

    /// (自由な数の和, 族の順の和)（D6 の並べ方。窓が 2 つあれば足す）
    fn key(&self) -> (usize, u32) {
        self.families().fold((0, 0), |(f, o), fam| (f + fam.free(), o + fam.order()))
    }

    fn families(&self) -> impl Iterator<Item = &Family> {
        self.windows.iter().filter_map(|w| match w {
            Win::Fam(f) => Some(f),
            Win::Fixed(_) => None,
        })
    }

    /// 周期（くり返し・交互の族・周期 3 の符号の最小公倍数）
    fn period(&self) -> i64 {
        let mut p = self.signs.period();
        for f in self.families() {
            let q = f.period();
            p = p / gcd_i(p, q) * q;
        }
        p
    }
}

fn gcd_i(a: i64, b: i64) -> i64 {
    if b == 0 {
        a.abs()
    } else {
        gcd_i(b, a % b)
    }
}

/// 符号の式 s と大きさ m の積（分数なら分子に掛ける: (−1)^k / (2k + 1)）
fn signed(s: Expr, m: Expr) -> Expr {
    if matches!(&s, Expr::Neg(a) if matches!(**a, Expr::Num(v) if v == 1.0)) {
        return match m {
            Expr::Neg(inner) => *inner,
            m => Expr::Neg(Box::new(m)),
        };
    }
    match m {
        Expr::Bin(BinOp::Div, n, d) if matches!(*n, Expr::Num(v) if v == 1.0) => Expr::Bin(BinOp::Div, Box::new(s), d),
        Expr::Bin(BinOp::Div, n, d) => Expr::Bin(BinOp::Div, Box::new(Expr::Bin(BinOp::Mul, Box::new(s), n)), d),
        Expr::Num(v) if v == 1.0 => s,
        m => Expr::Bin(BinOp::Mul, Box::new(s), Box::new(m)),
    }
}

/// 窓を入れた後の形を整える（x¹ → x、1·x → x、x/1 → x、x + 0 → x、x⁰ → 1）
fn tidy(e: Expr) -> Expr {
    let one = |e: &Expr| matches!(e, Expr::Num(v) if *v == 1.0);
    let zero = |e: &Expr| matches!(e, Expr::Num(v) if *v == 0.0);
    match e {
        Expr::Bin(op, a, b) => {
            let (a, b) = (tidy(*a), tidy(*b));
            match op {
                BinOp::Pow if one(&b) => a,
                BinOp::Pow if zero(&b) => Expr::Num(1.0),
                BinOp::Mul if one(&a) => b,
                BinOp::Mul if one(&b) => a,
                BinOp::Div if one(&b) => a,
                BinOp::Add if zero(&b) => a,
                BinOp::Add if zero(&a) => b,
                BinOp::Sub if zero(&b) => a,
                _ => Expr::Bin(op, Box::new(a), Box::new(b)),
            }
        }
        Expr::Neg(a) => match tidy(*a) {
            Expr::Neg(inner) => *inner,
            Expr::Num(v) if v == 0.0 => Expr::Num(0.0),
            a => Expr::Neg(Box::new(a)),
        },
        Expr::Call(f, args) => Expr::Call(f, args.into_iter().map(tidy).collect()),
        Expr::Index { name, index } => Expr::Index { name, index: Box::new(tidy(*index)) },
        e => e,
    }
}

/// 数を入れた番号（j = 定数）の Index
fn at_j(j: i64) -> Index {
    Index { a: 0, b: j }
}

/// 見本の値（文字の値。整数や小さい分数を避けた数）
const SAMPLES: [f64; 2] = [0.3719, 1.2913];

/// 文字に見本の値を入れた式の値（`set` は見本の組。式に計算できない記法（数列の項など）があれば None）
fn sample_value(e: &Expr, set: usize) -> Option<f64> {
    let mut vars = Vec::new();
    e.collect_vars(&mut vars);
    let names: Vec<&str> = vars.iter().map(String::as_str).collect();
    let prog = crate::eval::Program::compile(e, &names).ok()?;
    let cols: Vec<Vec<f64>> = (0..vars.len()).map(|i| vec![SAMPLES[set] + 0.1173 * i as f64]).collect();
    let inputs: Vec<&[f64]> = cols.iter().map(Vec::as_slice).collect();
    let mut out = [0.0];
    prog.eval_batch_real(&inputs, &mut out);
    out[0].is_finite().then_some(out[0])
}

/// 2 つの式が同じ値か（見本の値 2 組で）
fn same_value(a: &Expr, b: &Expr) -> bool {
    (0..SAMPLES.len()).all(|s| matches!((sample_value(a, s), sample_value(b, s)), (Some(x), Some(y)) if (x - y).abs() <= 1e-9 * x.abs().max(y.abs()).max(1.0)))
}

/// 規則の次の項の見本（候補の食い違いを比べる。D6）: 値が計算できれば値、できなければ式の文字
fn predictions(rule: &Rule, from: i64, n: usize) -> Vec<String> {
    let k = Expr::Var("k".into());
    (0..n as i64)
        .map(|i| {
            let t = rule.term(at_j(from + i), &k);
            match sample_value(&t, 0) {
                Some(v) => format!("{v:.12e}"),
                None => show::tex(&t),
            }
        })
        .collect()
}

/// 書いた項（`terms`）の大きさに合う規則を、(自由な数, 族の順) のいちばん小さい組で全部（符号は後で決める）。
/// 型は、書いた項それぞれを型にした形（数の字句ごとの窓と、数の部分木ごとの窓）を全部試す。先頭の項が型に合わなければ（x と x^3/3!）、
/// その項は規則の式の値で確かめる（確かめの項に数える）
fn magnitude_rules(terms: &[Expr]) -> Vec<Rule> {
    let m = terms.len();
    let mut found: Vec<Rule> = Vec::new();
    let mut tried: Vec<Expr> = Vec::new();
    for r in (0..m).rev() {
        for collapsed in [false, true] {
            let tpl = template_of(&terms[r], collapsed);
            if tried.contains(&tpl.expr) {
                continue;
            }
            tried.push(tpl.expr.clone());
            let n = tpl.originals.len();
            let binds: Vec<Option<Vec<Option<Bind>>>> = terms
                .iter()
                .map(|t| {
                    let mut w = vec![None; n];
                    unify(&tpl.expr, t, &mut w, false).then_some(w)
                })
                .collect();
            // 型に合わない項は先頭だけ（2 項以上は型に合うこと）
            let c = binds.iter().position(Option::is_some).unwrap_or(m);
            if m - c < 2 || binds[c..].iter().any(Option::is_none) {
                continue;
            }
            // 窓ごとの値の列
            let mut choices: Vec<Vec<Win>> = Vec::new();
            let mut ok = true;
            for i in 0..n {
                let col: Vec<Option<f64>> = binds[c..].iter().map(|b| match b.as_ref().and_then(|w| w[i].clone()) {
                    Some(Bind::Num(v)) => Some(v),
                    _ => None,
                }).collect();
                if col.iter().any(Option::is_none) {
                    ok = false;
                    break;
                }
                let col: Vec<f64> = col.into_iter().flatten().collect();
                if col.iter().all(|v| close(*v, col[0])) {
                    // 値の変わらない窓は、もとの式のまま（型に合わせて 1 を入れた窓なら 1）
                    let orig = if close(const_value(&tpl.originals[i]).unwrap_or(f64::NAN), col[0]) { tpl.originals[i].clone() } else { Expr::Num(col[0]) };
                    choices.push(vec![Win::Fixed(orig)]);
                    continue;
                }
                let Some(qs) = col.iter().map(|v| Q::from_f64(*v)).collect::<Option<Vec<Q>>>() else {
                    ok = false;
                    break;
                };
                let fams = fit::fit(&qs, c as i64, c);
                if fams.is_empty() {
                    ok = false;
                    break;
                }
                choices.push(fams.into_iter().take(6).map(Win::Fam).collect());
            }
            if !ok {
                continue;
            }
            // 窓の候補の組み合わせ（多ければ先頭だけ）
            let total: usize = choices.iter().map(Vec::len).product();
            if total > 4096 {
                for ch in &mut choices {
                    ch.truncate(1);
                }
            }
            for combo in combinations(&choices) {
                let rule = Rule { template: tpl.expr.clone(), windows: combo, signs: Signs::Const(1), checked: c };
                // 型に合わなかった先頭の項は、規則の式の値で確かめる
                if (0..c).all(|j| same_value(&rule.magnitude(at_j(j as i64), &Expr::Var("k".into())), &terms[j])) {
                    found.push(rule);
                }
            }
        }
    }
    let Some(best) = found.iter().map(|r| (r.key(), r.checked)).min() else { return Vec::new() };
    found.into_iter().filter(|r| (r.key(), r.checked) == best).collect()
}

/// 候補の組み合わせを全部（左の窓から）
fn combinations(choices: &[Vec<Win>]) -> Vec<Vec<Win>> {
    let mut out: Vec<Vec<Win>> = vec![Vec::new()];
    for ch in choices {
        let mut next = Vec::new();
        for prefix in &out {
            for c in ch {
                let mut p = prefix.clone();
                p.push(c.clone());
                next.push(p);
            }
        }
        out = next;
    }
    out
}

/// 終わりの項の番号（数か、文字の 1 次式 Σ cᵢ sᵢ + c）
#[derive(Clone, Debug, PartialEq)]
enum JEnd {
    Num(i64),
    Lin(Vec<(String, Q)>, Q),
}

/// 文字の 1 次式（係数は分数）。1 次式でなければ None
fn lin_form(e: &Expr) -> Option<(Vec<(String, Q)>, Q)> {
    fn add(a: (Vec<(String, Q)>, Q), b: (Vec<(String, Q)>, Q), sign: i128) -> Option<(Vec<(String, Q)>, Q)> {
        let s = Q { n: sign, d: 1 };
        let (mut coef, c) = a;
        for (name, q) in b.0 {
            let q = q.mul(s)?;
            match coef.iter_mut().find(|(n, _)| *n == name) {
                Some((_, x)) => *x = x.add(q)?,
                None => coef.push((name, q)),
            }
        }
        coef.retain(|(_, q)| !q.is_zero());
        Some((coef, c.add(b.1.mul(s)?)?))
    }
    fn scale(a: (Vec<(String, Q)>, Q), k: Q) -> Option<(Vec<(String, Q)>, Q)> {
        let coef = a.0.into_iter().map(|(n, q)| Some((n, q.mul(k)?))).collect::<Option<Vec<_>>>()?;
        Some((coef, a.1.mul(k)?))
    }
    match e {
        Expr::Num(v) => Some((Vec::new(), Q::from_f64(*v)?)),
        Expr::Var(n) => Some((vec![(n.clone(), Q::ONE)], Q::ZERO)),
        Expr::Neg(a) => scale(lin_form(a)?, Q::int(-1)),
        Expr::Bin(BinOp::Add, a, b) => add(lin_form(a)?, lin_form(b)?, 1),
        Expr::Bin(BinOp::Sub, a, b) => add(lin_form(a)?, lin_form(b)?, -1),
        Expr::Bin(BinOp::Mul, a, b) => {
            let (x, y) = (lin_form(a)?, lin_form(b)?);
            if x.0.is_empty() {
                scale(y, x.1)
            } else if y.0.is_empty() {
                scale(x, y.1)
            } else {
                None
            }
        }
        Expr::Bin(BinOp::Div, a, b) => {
            let y = lin_form(b)?;
            if !y.0.is_empty() {
                return None;
            }
            scale(lin_form(a)?, y.1.recip()?)
        }
        _ => None,
    }
}

/// 族 f の値が式 E になる番号 j（文字の 1 次式）。等差なら E の 1 次式を解く。ほかは E の文字が 1 つのとき、
/// 文字に 1〜12 を入れた値の番号を探し、番号が文字の 1 次式に並ぶか確かめる（2^n → n、n² → n − 1、n(n + 1) → n − 1）
fn solve_symbolic(f: &Family, e: &Expr) -> Option<JEnd> {
    if let Family::Arith { a, d } = f {
        if let Some((coef, c)) = lin_form(e) {
            let coef = coef.into_iter().map(|(n, q)| Some((n, q.div(*d)?))).collect::<Option<Vec<_>>>()?;
            return Some(JEnd::Lin(coef, c.sub(*a)?.div(*d)?));
        }
    }
    let mut vars = Vec::new();
    e.collect_vars(&mut vars);
    let [s] = vars.as_slice() else { return None };
    let prog = crate::eval::Program::compile(e, &[s.as_str()]).ok()?;
    let mut points: Vec<(i64, i64)> = Vec::new();
    for n in 1..=12i64 {
        let mut out = [0.0];
        prog.eval_batch_real(&[&[n as f64]], &mut out);
        let Some(q) = Q::from_f64(out[0]) else { continue };
        if let Some(j) = f.inverse(q, 0) {
            points.push((n, j));
        }
    }
    if points.len() < 4 {
        return None;
    }
    let (n0, j0) = points[0];
    let (n1, j1) = points[1];
    let alpha = Q::new((j1 - j0) as i128, (n1 - n0) as i128)?;
    let beta = Q::int(j0).sub(alpha.mul(Q::int(n0))?)?;
    if alpha.n <= 0 || !points.iter().all(|&(n, j)| alpha.mul(Q::int(n)).and_then(|x| x.add(beta)) == Some(Q::int(j))) {
        return None;
    }
    Some(JEnd::Lin(vec![(s.clone(), alpha)], beta))
}

/// 終わりの番号 + k₀ の式
fn end_expr(j: &JEnd, k0: i64) -> Expr {
    match j {
        JEnd::Num(j) => Expr::Num((j + k0) as f64),
        JEnd::Lin(coef, c) => {
            let c = c.add(Q::int(k0)).unwrap_or(*c);
            match coef.as_slice() {
                [(s, a)] => fit::lin_expr(*a, &Expr::Var(s.clone()), c),
                _ => {
                    let mut out: Option<Expr> = None;
                    for (s, a) in coef {
                        let t = fit::lin_expr(*a, &Expr::Var(s.clone()), Q::ZERO);
                        out = Some(match out {
                            None => t,
                            Some(acc) => Expr::Bin(BinOp::Add, Box::new(acc), Box::new(t)),
                        });
                    }
                    let acc = out.unwrap_or(Expr::Num(0.0));
                    if c.is_zero() {
                        acc
                    } else {
                        Expr::Bin(BinOp::Add, Box::new(acc), Box::new(fit::q_expr(c)))
                    }
                }
            }
        }
    }
}

/// 終わりの項 `end` の番号（2.3 の 5）
fn end_index(rule: &Rule, end: &Expr, written: &str) -> Result<JEnd, String> {
    // 値の変わらない窓は、もとの式を戻した型で照らし合わせる
    let fixed = rule.template.substitute(&|name| {
        let i = window_id(name)?;
        match &rule.windows[i] {
            Win::Fixed(e) => Some(e.clone()),
            Win::Fam(_) => None,
        }
    });
    let n = rule.windows.len();
    let mut w = vec![None; n];
    let shape_error = || format!("最後の項 {} の形が、前の項（{written}）の形と合いません", show::plain(end));
    if !unify(&fixed, end, &mut w, true) {
        return Err(shape_error());
    }
    let not_in = || format!("最後の項 {} は並び {written} に入りません", show::plain(end));
    let mut found: Option<JEnd> = None;
    for (i, win) in rule.windows.iter().enumerate() {
        let Win::Fam(f) = win else { continue };
        let j = match &w[i] {
            Some(Bind::Num(v)) => JEnd::Num(Q::from_f64(*v).and_then(|q| f.inverse(q, 0)).ok_or_else(not_in)?),
            Some(Bind::Sym(e)) => solve_symbolic(f, e).ok_or_else(|| format!("最後の項 {} から、項の番号が決まりません（並び {written} の何番目かを読めません）", show::plain(end)))?,
            None => return Err(shape_error()),
        };
        match &found {
            None => found = Some(j),
            Some(prev) if *prev == j => {}
            Some(_) => return Err(not_in()),
        }
    }
    found.ok_or_else(|| format!("最後の項 {} から、項の数が決まりません（項がどれも同じです）", show::plain(end)))
}

/// 2 つの項を等差と読んだ窓を、等比・べきに読み直して、最後の項に合う規則
fn by_the_end(rule: &Rule, end: &Expr, written: &str) -> Option<(Rule, JEnd)> {
    let ratio = |a: &Q, d: &Q| a.add(*d)?.div(*a).filter(|r| r.to_f64() > 0.0 && *r != Q::ONE);
    let geometric = |a: &Q, d: &Q| Some(Family::Geom { a: *a, r: ratio(a, d)? });
    let power = |a: &Q, d: &Q| {
        let p = ratio(a, d)?.to_f64().log2();
        (p.fract() == 0.0 && p.abs() <= 6.0).then_some(Family::Power { c: *a, p: p as i32 })
    };
    let readings: [&dyn Fn(&Q, &Q) -> Option<Family>; 2] = [&geometric, &power];
    let found = readings.into_iter().find_map(|read| {
        let mut other = rule.clone();
        for w in &mut other.windows {
            if let Win::Fam(Family::Arith { a, d }) = w {
                *w = Win::Fam(read(a, d)?);
            }
        }
        end_index(&other, end, written).ok().map(|j| (other, j))
    });
    found
}

/// $\frac1{n+1}+\frac1{n+2}+\cdots+\frac1{2n}$ のように、最後の項が $n+n$ をまとめた $2n$ で書いてあるときの番号:
/// 番号を $\alpha n+\beta$ と置いた項が、最後の項と同じ値になるもの
fn merged_end(rule: &Rule, end: &Expr) -> Option<JEnd> {
    let mut moving = rule.windows.iter().enumerate().filter_map(|(i, w)| if let Win::Fam(f) = w { Some((i, f)) } else { None });
    let (Some((own, Family::Arith { a, d })), None) = (moving.next(), moving.next()) else { return None };
    let fixed = |i: usize| if let Some(Win::Fixed(e)) = rule.windows.get(i) { Some(e.clone()) } else { None };
    let mut vars = Vec::new();
    rule.template.collect_vars(&mut vars);
    end.collect_vars(&mut vars);
    vars.retain(|v| window_id(v).is_none());
    vars.dedup();
    let [s] = vars.as_slice() else { return None };
    let value = |e: &Expr, at: f64| {
        let p = crate::eval::Program::compile(e, &[s.as_str()]).ok()?;
        let mut out = [0.0];
        p.eval_batch_real(&[&[at]], &mut out);
        out[0].is_finite().then_some(out[0])
    };
    let shared = {
        let mut own = Vec::new();
        rule.template.collect_vars(&mut own);
        own.contains(s)
    };
    shared.then_some(())?;
    for alpha in 1..=3i64 {
        for beta in -2..=2i64 {
            let fits = [3.0, 5.0, 8.0, 13.0].iter().all(|at| {
                let w = a.to_f64() + d.to_f64() * (alpha as f64 * at + beta as f64);
                let term = rule.template.substitute(&|n| window_id(n).and_then(|i| if i == own { Some(Expr::Num(w)) } else { fixed(i) }));
                value(&term, *at).zip(value(end, *at)).is_some_and(|(x, y)| close(x, y))
            });
            if fits {
                return Some(JEnd::Lin(vec![(s.clone(), Q::int(alpha))], Q::int(beta)));
            }
        }
    }
    None
}

/// 和の文字（項に使われていない名前）
fn free_name(used: &[String], candidates: &[&str]) -> String {
    candidates.iter().find(|c| !used.iter().any(|u| u == *c)).copied().unwrap_or(candidates[0]).to_string()
}

/// 鎖で使われている名前（変数・数列の名前）
fn used_names(chain: &Chain) -> Vec<String> {
    let mut vars = Vec::new();
    let used: RefCell<Vec<String>> = RefCell::new(Vec::new());
    for it in chain.terms.iter().chain(chain.end.iter()).chain(chain.after.iter()) {
        it.expr.collect_vars(&mut vars);
        it.expr.rewrite(&|n| {
            if let Expr::Index { name, .. } | Expr::Apply { name, .. } = n {
                used.borrow_mut().push(name.clone());
            }
            None
        });
    }
    vars.extend(used.into_inner());
    vars
}

/// 式の長さ（k₀ の選び方: 節の数、同じなら 0・1 でない数の数）
fn measure(e: &Expr) -> (usize, usize) {
    let numbers = RefCell::new(0usize);
    e.rewrite(&|n| {
        if let Expr::Num(v) = n {
            if *v != 0.0 && *v != 1.0 {
                *numbers.borrow_mut() += 1;
            }
        }
        None
    });
    (e.node_count(), numbers.into_inner())
}

/// 書き直した結果
struct Built {
    expr: Expr,
    reading: Reading,
}

/// 書いた項の文字（誤りの文に入れる「1, 2, 4, …」）
fn written_text(chain: &Chain) -> String {
    let mut parts: Vec<String> = Vec::new();
    for t in &chain.terms {
        let s = show::plain(&t.expr);
        parts.push(if t.sign < 0 { format!("−{s}") } else { s });
    }
    parts.push("…".into());
    parts.join(", ")
}

/// 番号の付いた変数だけが変わる有限の並び $x_1^2+\cdots+x_5^2$（x1, …, x5 は別々の変数で、数列ではない。mi1）: 項を全部書き並べる。
/// 番号のほかの数が動く・番号が等差でないなら None（今までの道）
fn numbered(chain: &Chain) -> Option<Built> {
    /// 書き並べる項の数の上限（これより長い並びは、今までの道の誤りのまま）
    const MOST: i64 = 64;
    let end = chain.end.as_ref()?;
    // 番号の付いた変数の番号（1 種類だけ）を抜いた形
    let bare = |e: &Expr| -> Option<(i64, Expr)> {
        let seen: RefCell<Vec<i64>> = RefCell::new(Vec::new());
        let shape = e.rewrite(&|n| {
            let Expr::Var(v) = n else { return None };
            let (base, k) = split_digits(v)?;
            if crate::expand::seq_def(base).is_some() {
                return None;
            }
            seen.borrow_mut().push(k);
            Some(Expr::Var(format!("{base}#")))
        });
        let seen = seen.into_inner();
        let k = *seen.first()?;
        seen.iter().all(|s| *s == k).then_some((k, shape))
    };
    let (first, shape) = bare(&chain.terms.first()?.expr)?;
    let step = match chain.terms.get(1) {
        Some(t) => bare(&t.expr)?.0 - first,
        None => 1,
    };
    let sign = chain.terms[0].sign;
    let same = |t: &Item, k: Option<i64>| t.sign == sign && bare(&t.expr).is_some_and(|(j, s)| s == shape && k.is_none_or(|k| j == k));
    let (last, _) = bare(&end.expr)?;
    let count = if step > 0 && (last - first) % step == 0 { (last - first) / step + 1 } else { return None };
    if !(chain.terms.len() as i64 + 1..=MOST).contains(&count) || chain.dots_sign != sign && !chain.product || !same(end, None) || !chain.terms.iter().enumerate().all(|(i, t)| same(t, Some(first + i as i64 * step))) {
        return None;
    }
    let term = |k: i64| {
        let e = shape.rewrite(&|n| match n {
            Expr::Var(v) => v.strip_suffix('#').map(|b| Expr::Var(format!("{b}{k}"))),
            _ => None,
        });
        if sign < 0 { Expr::Neg(Box::new(e)) } else { e }
    };
    let op = if chain.product { BinOp::Mul } else { BinOp::Add };
    let expr = (0..count).map(|i| term(first + i * step)).reduce(|a, b| Expr::Bin(op, Box::new(a), Box::new(b)))?;
    let latex = format!("{}\\quad\\text{{（{count} 個の変数の{}）}}", show::tex(&expr), if chain.product { "積" } else { "和" });
    Some(Built { expr, reading: Reading { shape: Shape::Terms { product: chain.product }, latex, rewritten: String::new() } })
}

/// 項の並びを読み取って Σ・Π に書き直す（2.3 の全部）
fn infer(chain: &Chain) -> Result<Built, String> {
    if let Some(built) = numbered(chain) {
        return Ok(built);
    }
    let written = written_text(chain);
    finish(chain, magnitude_rule(chain, &written)?, &written)
}

/// 書いた項の大きさの規則（1 つに決まらなければ、わけ）
fn magnitude_rule(chain: &Chain, written: &str) -> Result<Rule, String> {
    let m = chain.terms.len();
    let what = if chain.product { "積" } else { "和" };
    let exprs: Vec<Expr> = chain.terms.iter().map(|t| t.expr.clone()).collect();
    // 1. 大きさの規則
    if m <= 2 && chain.end.is_some() {
        // D4 の例外: 終わりがあって書いた項が 1・2 つなら、今のリストと同じ等差（1 つなら公差 1）
        arithmetic_rule(&exprs, chain.end.as_ref().map(|e| &e.expr))
    } else {
        if m < 3 {
            return Err(two_terms_message(chain, what));
        }
        let rules = magnitude_rules(&exprs);
        let Some(first) = rules.first().cloned() else {
            // 3 項なら、もう 1 項書けば決まることがある
            let more = if m == 3 { "。… の前にもう 1 項書くと、2 次式の並びなども読めます" } else { "" };
            return Err(format!("規則を読み取れません（{written} の次の項が 1 つに決まる型がありません。等差・等比・べき・階乗などの並びにしてください{more}）"));
        };
        // D6: 同じ鎖の読み方の候補で、次の 5 項が食い違えば決めない
        let mut distinct: Vec<(Vec<String>, Rule)> = Vec::new();
        for r in rules {
            let p = predictions(&r, m as i64, 5);
            if !distinct.iter().any(|(q, _)| *q == p) {
                distinct.push((p, r));
            }
        }
        if distinct.len() > 1 {
            let rules: Vec<Rule> = distinct.into_iter().map(|(_, r)| r).collect();
            // 候補ごとの明示の書き方（画面の候補のボタン。EL9）
            for r in rules.iter().take(3) {
                if let Ok(built) = finish(chain, r.clone(), written) {
                    record_candidate(candidate_text(r, m), built.reading.rewritten);
                }
            }
            return Err(ambiguous_message(&rules, chain, m));
        }
        Ok(first)
    }
}

/// 組・行列の行の並び `x_1, x_2, …, x_n` の成分の全部（書いた項と終わりの項も入る）。規則は、和・積の … と同じ読み。
/// `family` は番号の付く名前か、`count` は終わりの番号の式の値
pub(crate) fn listed_items(terms: &[Expr], end: &Expr, family: &dyn Fn(&str) -> bool, count: &mut dyn FnMut(&Expr) -> Option<i64>) -> Result<Vec<Expr>, String> {
    let fix = |e: &Expr| {
        let expr = e.rewrite(&|n| {
            let Expr::Var(v) = n else { return None };
            let (base, k) = split_digits(v)?;
            family(base).then(|| Expr::Index { name: base.to_string(), index: Box::new(Expr::Num(k as f64)) })
        });
        Item { sign: 1, expr }
    };
    let mut terms: Vec<Item> = terms.iter().map(fix).collect();
    let mut end = Some(fix(end));
    normalize_indices(&mut terms, &mut end);
    let chain = Chain { product: true, terms, dots_sign: 1, end, after: Vec::new() };
    let written = written_text(&chain);
    let rule = magnitude_rule(&chain, &written);
    // Σ・Π への書き直しの候補は、組には使えない
    CANDIDATES.with(|c| c.borrow_mut().clear());
    let rule = rule?;
    // 1, 1, 2, … のように、2 つの並びを交ぜた規則は、交ぜた並びごとに 2 項では決めない（1, 1, 2, 3, 5 とも読める）
    let period = rule.families().map(Family::period).max().unwrap_or(1).max(1) as usize;
    if period > 1 && chain.terms.len() <= 2 * period {
        return Err(format!("規則が 1 つに決まりません（{written}）。項をもう少し書いてください"));
    }
    let last = &chain.end.as_ref().expect("今入れた").expr;
    let at = end_expr(&end_index(&rule, last, &written)?, 0);
    let n = count(&at).ok_or_else(|| format!("最後の項 {} の番号が、整数に決まりません（文字の値を、スライダーか式の行で決めてください）", show::plain(last)))?;
    if n < chain.terms.len() as i64 - 1 {
        return Err(format!("最後の項 {} は、書いた項より前の項です（並び {written}）", show::plain(last)));
    }
    let v = Expr::Var("k".into());
    Ok((0..=n).map(|j| rule.magnitude(at_j(j), &v)).collect())
}

/// 大きさの規則が決まった後（符号・終わり・始まり・まとめ）から Σ・Π に書き直す
fn finish(chain: &Chain, mut rule: Rule, written: &str) -> Result<Built, String> {
    let m = chain.terms.len();
    // 2. 符号（D8）
    if !chain.product {
        // 書いた項の符号で族が決まれば、… の前の符号はその確かめ（1 − 1/3 + 1/5 + ⋯ は交互なので誤り）。
        // 書いた項だけでは決まらないときは、… の前の符号も並びに入れて決める
        let mut signs: Vec<i8> = chain.terms.iter().map(|t| t.sign).collect();
        let base = fit::fit_signs(&signs);
        signs.push(chain.dots_sign);
        rule.signs = match base.first() {
            Some(s) if s.at(m as i64) == chain.dots_sign => *s,
            Some(s) => {
                let next = rule.magnitude(at_j(m as i64), &Expr::Var("k".into()));
                let want = if s.at(m as i64) < 0 { "−" } else { "" };
                let op = if chain.dots_sign < 0 { "−" } else { "+" };
                return Err(format!("… の前の {op} は、次の項 {want}{} の符号と合いません（符号の並びは {}）", show::plain(&next), sign_text(&signs[..m])));
            }
            None => match fit::fit_signs(&signs).first() {
                Some(s) => *s,
                None => return Err(format!("項の符号の並び {} が読めません（+ と − を、同じか交互にしてください）", sign_text(&signs))),
            },
        };
    }
    // 3. 終わりの番号
    let end = match &chain.end {
        None => None,
        Some(e) => {
            let j = match end_index(&rule, &e.expr, written) {
                Ok(j) => j,
                Err(_) if merged_end(&rule, &e.expr).is_some() => merged_end(&rule, &e.expr).ok_or("")?,
                // 書いた項が 2 つだけの 2, 4, …, 2^n・1, 4, …, n² は、最後の項の形で決める
                Err(why) if m == 2 => {
                    let (other, j) = by_the_end(&rule, &e.expr, written).ok_or(why)?;
                    rule = other;
                    j
                }
                Err(why) => return Err(why),
            };
            if let JEnd::Num(j) = j {
                if j < m as i64 - 1 {
                    return Err(format!("最後の項 {} は、書いた項より前の項です（並び {written}）", show::plain(&e.expr)));
                }
                if !chain.product && rule.signs.at(j) != e.sign {
                    return Err(format!("最後の項 {} の符号が、並び {written} の符号と合いません", show::plain(&e.expr)));
                }
            }
            Some(j)
        }
    };
    // 4. 和の文字と k₀（一般項の式が短くなるほう。同じなら 1）
    let used = used_names(chain);
    let var = free_name(&used, &["k", "j", "m", "l", "r", "s", "t", "u"]);
    let v = Expr::Var(var.clone());
    let mut starts: Vec<i64> = vec![1, 0];
    for f in rule.families() {
        // 窓が k そのものになる始まり（(1 − 1/2²)(1 − 1/3²)⋯ は k = 2 から 1 − 1/k²）
        if let Family::Arith { a, d } = f {
            if *d == Q::ONE {
                if let Some(a) = a.as_i64().filter(|a| (2..=20).contains(a)) {
                    if !starts.contains(&a) {
                        starts.push(a);
                    }
                }
            }
        }
    }
    // 5. D9: くり返し・交互の族で、∞ まで続き、項が 0（積は 1）に近づくなら、周期の数ずつまとめる。
    // 符号だけの交互（1 − 1/3 + 1/5 − ⋯）はまとめない（2.2 の表の Σ (−1)^k/(2k + 1)）
    let period = rule.period();
    let repeats = rule.families().any(|f| f.period() > 1);
    let group = if repeats && end.is_none() && tends(&rule, chain.product, period) { period } else { 1 };
    let body_at = |k0: i64| -> Expr {
        if group == 1 {
            return rule.term(Index { a: 1, b: -k0 }, &v);
        }
        let parts: Vec<Expr> = (0..group).map(|r| rule.term(Index { a: group, b: r - group * k0 }, &v)).collect();
        let op = if chain.product { BinOp::Mul } else { BinOp::Add };
        parts.into_iter().reduce(|a, b| Expr::Bin(op, Box::new(a), Box::new(b))).unwrap_or(Expr::Num(0.0))
    };
    // 一般項と終わりの式の長さ（1 + 3 + ⋯ + (2n − 1) は k = 1〜n の 2k − 1、1 + 3 + ⋯ + (2n + 1) は k = 0〜n の 2k + 1）
    let cost = |k0: i64| {
        let (a, b) = measure(&body_at(k0));
        let (c, d) = end.as_ref().map_or((0, 0), |j| measure(&end_expr(j, k0)));
        (a + c, b + d)
    };
    let k0 = if group == 1 {
        *starts.iter().min_by_key(|&&k0| cost(k0)).unwrap_or(&1)
    } else {
        *[1, 0].iter().min_by_key(|&&k0| cost(k0)).unwrap_or(&1)
    };
    let body = body_at(k0);
    let hi = match &end {
        None => Expr::Num(f64::INFINITY),
        Some(j) => end_expr(j, k0),
    };
    let op = if chain.product { "prod" } else { "sum" };
    let expr = Expr::Binder { op: op.into(), var: var.clone(), args: vec![Expr::Num(k0 as f64), hi.clone()], body: Box::new(body.clone()) };
    let mut reading = terms_reading(chain.product, &used, &var, &body, k0, end.as_ref().map(|_| &hi), group);
    // 終わりの項の後ろの項（Σ の外に足す・掛ける）があると、Σ・Π だけでは元の式と別物になる
    if !chain.after.is_empty() {
        reading.rewritten.clear();
    }
    Ok(Built { expr, reading })
}

/// 符号の並びの文字（+, −, +）
fn sign_text(signs: &[i8]) -> String {
    signs.iter().map(|s| if *s < 0 { "−" } else { "+" }).collect::<Vec<_>>().join(", ")
}

/// D4 の例外の規則: 書いた項（1・2 つ）と終わりの項を同じ型にそろえ、変わる窓を等差にする（1 つなら公差 1）
fn arithmetic_rule(terms: &[Expr], end: Option<&Expr>) -> Result<Rule, String> {
    let Some(end) = end else { return Err("内部エラー: 終わりの無い等差".into()) };
    let last = terms.last().ok_or("内部エラー: 項が無い")?;
    let tpl = template_of(last, false);
    let n = tpl.originals.len();
    let unified: Vec<Vec<Option<Bind>>> = terms
        .iter()
        .map(|t| {
            let mut w = vec![None; n];
            unify(&tpl.expr, t, &mut w, false).then_some(w)
        })
        .collect::<Option<Vec<_>>>()
        .ok_or_else(|| format!("項 {} の形がそろいません（同じ形の項を並べてください）", terms.iter().map(show::plain).collect::<Vec<_>>().join(", ")))?;
    let mut we = vec![None; n];
    let end_ok = unify(&tpl.expr, end, &mut we, true);
    let mut windows = Vec::new();
    for i in 0..n {
        let vals: Vec<f64> = unified.iter().filter_map(|w| match &w[i] {
            Some(Bind::Num(v)) => Some(*v),
            _ => None,
        }).collect();
        if vals.len() != terms.len() {
            return Err("内部エラー: 窓の値".into());
        }
        let varies = if terms.len() == 2 {
            !close(vals[0], vals[1])
        } else {
            // 1 項だけ: 終わりの項で値が変わる窓（1 + ⋯ + n の 1）
            end_ok && !matches!(&we[i], Some(Bind::Num(v)) if close(*v, vals[0]))
        };
        if !varies {
            windows.push(Win::Fixed(if terms.len() == 1 || close(const_value(&tpl.originals[i]).unwrap_or(f64::NAN), vals[0]) { tpl.originals[i].clone() } else { Expr::Num(vals[0]) }));
            continue;
        }
        let a = Q::from_f64(vals[0]).ok_or("項の数を分数として読めません")?;
        let d = if terms.len() == 2 { Q::from_f64(vals[1]).and_then(|b| b.sub(a)).ok_or("項の数を分数として読めません")? } else { Q::ONE };
        windows.push(Win::Fam(Family::Arith { a, d }));
    }
    Ok(Rule { template: tpl.expr, windows, signs: Signs::Const(1), checked: 0 })
}

/// 2 項だけで終わりの無い和・積（D4）: 等差と等比の次の項を示して 3 項目を求める
fn two_terms_message(chain: &Chain, what: &str) -> String {
    let mut hint = String::new();
    if chain.terms.len() == 2 {
        let exprs: Vec<Expr> = chain.terms.iter().map(|t| t.expr.clone()).collect();
        let tpl = template_of(&exprs[1], false);
        let n = tpl.originals.len();
        let binds: Option<Vec<Vec<Option<Bind>>>> = exprs
            .iter()
            .map(|t| {
                let mut w = vec![None; n];
                unify(&tpl.expr, t, &mut w, false).then_some(w)
            })
            .collect();
        if let Some(b) = binds {
            let next = |geometric: bool| -> Option<String> {
                let subs: Vec<Expr> = (0..n)
                    .map(|i| {
                        let (Some(Bind::Num(x)), Some(Bind::Num(y))) = (&b[0][i], &b[1][i]) else { return None };
                        let z = if geometric { y * y / x } else { 2.0 * y - x };
                        if !z.is_finite() {
                            return None;
                        }
                        Some(Q::from_f64(z).map(fit::q_expr).unwrap_or(Expr::Num(z)))
                    })
                    .collect::<Option<Vec<_>>>()?;
                Some(show::plain(&tidy(tpl.expr.substitute(&|name| window_id(name).map(|i| subs[i].clone())))))
            };
            if let (Some(a), Some(g)) = (next(false), next(true)) {
                if a != g {
                    hint = format!("。等差なら次は {a}、等比なら次は {g} のように、2 項では決まりません");
                }
            }
        }
    }
    format!("終わりの無い{what}は、… の前に 3 項以上書いてください{hint}")
}

/// D6: 候補 1 つの文（次の 3 項と一般項）
fn candidate_text(r: &Rule, m: usize) -> String {
    let k = Expr::Var("k".into());
    let next: Vec<String> = (0..3).map(|i| show::plain(&r.magnitude(at_j(m as i64 + i), &k))).collect();
    format!("次が {}, … なら a_k = {}", next.join(", "), show::plain(&r.magnitude(Index { a: 1, b: 0 }, &k)))
}

/// D6: 読み方が 1 つに決まらないときの文（候補ごとに次の 3 項と一般項）
fn ambiguous_message(rules: &[Rule], chain: &Chain, m: usize) -> String {
    let cands: Vec<String> = rules.iter().take(3).map(|r| candidate_text(r, m)).collect();
    format!("規則が 1 つに決まりません（{}）。項をもう 1 つ書いてください（読み方の候補: {}）", written_text(chain), cands.join("／"))
}

/// D9: 項が 0（積は 1）に近づくか（番号 2¹⁰・2¹² のあたりの p 項の大きさで決める。文字を含む項は調べない）
fn tends(rule: &Rule, product: bool, p: i64) -> bool {
    let k = Expr::Var("#k".into());
    let body = rule.term(Index { a: 1, b: 0 }, &k);
    let mut vars = Vec::new();
    body.collect_vars(&mut vars);
    if vars.iter().any(|v| v != "#k") {
        return false;
    }
    let Ok(prog) = crate::eval::Program::compile(&body, &["#k"]) else { return false };
    let size = |from: i64| -> f64 {
        let ks: Vec<f64> = (from..from + p).map(|j| j as f64).collect();
        let mut out = vec![0.0; ks.len()];
        prog.eval_batch_real(&[&ks], &mut out);
        out.iter().map(|t| if product { (t - 1.0).abs() } else { t.abs() }).fold(0.0, f64::max)
    };
    let (d1, d2) = (size(1 << 10), size(1 << 12));
    d2.is_finite() && (d2 == 0.0 || (d2 <= 0.5 * d1 && d2 < 0.01))
}

/// 読み方の文（D7）: 「a_k = 一般項 (k = 0, 1, 2, …) Σ_{k=0}^{∞} a_k」と、明示の書き方
fn terms_reading(product: bool, used: &[String], var: &str, body: &Expr, k0: i64, hi: Option<&Expr>, group: i64) -> Reading {
    let a = free_name(used, &["a", "b", "c", "u"]);
    let k = show::tex(&Expr::Var(var.to_string()));
    let range = range_text(&k, k0, hi);
    let sym = if product { "\\prod" } else { "\\sum" };
    let top = hi.map_or("\\infty".to_string(), show::tex);
    let grouped = if group > 1 { format!("\\quad\\text{{（{group} 項ずつまとめた）}}") } else { String::new() };
    let latex = format!("{a}_{{{k}}}={}\\quad{range}\\quad{sym}_{{{k}={k0}}}^{{{top}}}{a}_{{{k}}}{grouped}", show::tex(body));
    let inner = match body {
        // Σ・Π の中身は直後の積のかたまり（README の総和）なので、括弧が要るのは和と − だけ
        Expr::Bin(BinOp::Add | BinOp::Sub, ..) | Expr::Neg(_) => format!("\\left({}\\right)", show::tex(body)),
        _ => show::tex(body),
    };
    let rewritten = format!("{sym}_{{{k}={k0}}}^{{{top}}}{inner}");
    Reading { shape: Shape::Terms { product }, latex, rewritten }
}

/// 番号の範囲の文（k = 0, 1, 2, …・k = 1, 2, …, n・k = 0, 1, …, 6）
fn range_text(k: &str, k0: i64, hi: Option<&Expr>) -> String {
    let inner = match hi {
        None => format!("{k}={},{},{},\\ldots", k0, k0 + 1, k0 + 2),
        Some(Expr::Num(n)) => {
            let n = *n as i64;
            match n - k0 {
                c if c <= 0 => format!("{k}={k0}"),
                1 => format!("{k}={},{}", k0, n),
                2 => format!("{k}={},{},{}", k0, k0 + 1, n),
                _ => format!("{k}={},{},\\ldots,{}", k0, k0 + 1, n),
            }
        }
        Some(e) => format!("{k}={},{},\\ldots,{}", k0, k0 + 1, show::tex(e)),
    };
    format!("\\left({inner}\\right)")
}

// ---------------------------------------------------------------- リスト（2.3 の 3・D10・D15）

const LIST_FORM: &str = "… は [1, 2, …, 10] か [1, …, 10] の形で使ってください";
const LIST_NOT_ENDING: &str = "… のリストが終わりません（並びの向きと最後の値を確かめてください）";
/// 終わりの無いリストを式の中に書いたとき（D10）
pub const INFINITE_LIST_HERE: &str = "終わりの無いリストは、ほかの式の中では使えません（[1, 4, 9, …, 100] のように終わりを書いてください）";

/// リストの要素の数の並び（… の前の値 `before` と後ろの値 `after`）。今の 1・2 項の等差（`[1, …, 10]`・`[1, 3, …, 9]`）は今と同じ計算、
/// 3 項以上は規則を読み取る（読み方の文を残す）。要素の数に上限は無い（D15。多いときの知らせは呼ぶ側）
pub fn list_items(before: &[f64], after: &[f64]) -> Result<Vec<f64>, String> {
    match (before.len(), after.len()) {
        (_, n) if n > 1 => Err("… の後ろには、最後の値を 1 つだけ書いてください".into()),
        (0, _) => Err(LIST_FORM.into()),
        (m, 0) => {
            // 規則が読めない並び（[2, 3, 5, 7, 11, …]）は、そちらの誤りを先に
            if m >= 3 {
                list_rule(before)?;
            }
            Err(INFINITE_LIST_HERE.into())
        }
        (1 | 2, _) => {
            let (first, last) = (before[0], after[0]);
            let step = if before.len() == 2 { before[1] - before[0] } else { 1.0 };
            if step == 0.0 || (last - first) / step < -1e-9 {
                return Err(LIST_NOT_ENDING.into());
            }
            let n = ((last - first) / step + 1e-9).floor() as usize + 1;
            Ok((0..n).map(|k| first + step * k as f64).collect())
        }
        _ => {
            let rule = list_rule(before)?;
            let end = after[0];
            let written = list_text(before);
            let not_in = || format!("最後の値 {} は並び {written} に入りません", show::plain(&Expr::Num(end)));
            let j = Q::from_f64(end).and_then(|q| rule.family.inverse(q, 0)).ok_or_else(not_in)?;
            if j < before.len() as i64 - 1 {
                return Err(not_in());
            }
            record(rule.reading(Some(j)));
            Ok((0..=j).map(|j| rule.family.value_f64(j)).collect())
        }
    }
}

/// リストの値の規則（族と、読み方の番号の始まり k₀）
#[derive(Clone, Debug)]
pub struct ListRule {
    family: Family,
    /// 番号の始まり（a_k の k = k₀ が最初の値）
    pub k0: i64,
}

impl ListRule {
    /// k 番目の値（k ≥ k₀）
    pub fn value(&self, k: i64) -> f64 {
        self.family.value_f64(k - self.k0)
    }

    /// 読み方の文（`last` は最後の値の番号 j。無ければ終わりの無い並び）
    fn reading(&self, last: Option<i64>) -> Reading {
        let k = Expr::Var("k".into());
        let body = self.family.expr(Index { a: 1, b: -self.k0 }, &k);
        let hi = last.map(|j| Expr::Num((j + self.k0) as f64));
        let latex = format!("a_{{k}}={}\\quad{}", show::tex(&tidy(body)), range_text("k", self.k0, hi.as_ref()));
        Reading { shape: Shape::List, latex, rewritten: String::new() }
    }
}

fn list_text(values: &[f64]) -> String {
    let mut parts: Vec<String> = values.iter().map(|v| show::plain(&Q::from_f64(*v).map(fit::q_expr).unwrap_or(Expr::Num(*v)))).collect();
    parts.push("…".into());
    parts.join(", ")
}

/// … の前の値の並びの規則（2 つなら等差、3 つ以上は族の当てはめ。D4・D6）
fn list_rule(before: &[f64]) -> Result<ListRule, String> {
    let written = list_text(before);
    let qs = before
        .iter()
        .map(|v| Q::from_f64(*v))
        .collect::<Option<Vec<Q>>>()
        .ok_or_else(|| format!("規則を読み取れません（{written} の値を分数として読めません）"))?;
    let family = match qs.as_slice() {
        [] | [_] => return Err("終わりの無いリストは、… の前に 2 つ以上の値を書いてください".into()),
        [a, b] => {
            let d = b.sub(*a).filter(|d| !d.is_zero()).ok_or(LIST_NOT_ENDING)?;
            Family::Arith { a: *a, d }
        }
        _ => {
            let fams = fit::fit(&qs, 0, 0);
            let Some(first) = fams.first().cloned() else {
                return Err(format!("規則を読み取れません（{written} の次の値が 1 つに決まる型がありません。等差・等比・べき・階乗などの並びにしてください）"));
            };
            // D6: いちばん前の組で次の 5 項が食い違う候補
            let m = qs.len() as i64;
            let mut distinct: Vec<&Family> = Vec::new();
            for f in fams.iter().filter(|f| f.key() == first.key()) {
                if !distinct.iter().any(|g| g.next(m, 5) == f.next(m, 5)) {
                    distinct.push(f);
                }
            }
            if distinct.len() > 1 {
                let k = Expr::Var("k".into());
                let cands: Vec<String> = distinct
                    .iter()
                    .take(3)
                    .map(|f| format!("次が {}, … なら a_k = {}", f.next(m, 3).iter().map(|v| show::plain(&Expr::Num(*v))).collect::<Vec<_>>().join(", "), show::plain(&tidy(f.expr(Index { a: 1, b: 0 }, &k)))))
                    .collect();
                return Err(format!("規則が 1 つに決まりません（{written}）。値をもう 1 つ書いてください（読み方の候補: {}）", cands.join("／")));
            }
            first
        }
    };
    // k₀: 一般項の式が短くなるほう（同じなら 1）
    let k = Expr::Var("k".into());
    let mut starts = vec![1i64, 0];
    if let Family::Arith { a, d } = &family {
        if *d == Q::ONE {
            if let Some(a) = a.as_i64().filter(|a| (2..=20).contains(a)) {
                starts.push(a);
            }
        }
    }
    let k0 = *starts.iter().min_by_key(|&&k0| measure(&tidy(family.expr(Index { a: 1, b: -k0 }, &k)))).unwrap_or(&1);
    Ok(ListRule { family, k0 })
}

/// 等差でない並び `values` の規則を、番号 `k` の式（始めの番号・エンジンの文・見せる文）に。書いた項が 4 つ以上で、規則が 1 つに決まるときだけ。
/// 決まらなければ、何が足りないか
/// `start` を渡せば、始めの番号をその数にする
pub(crate) fn rule_of(values: &[f64], k: &str, start: Option<i64>) -> Result<(i64, String, String), String> {
    let written = list_text(values);
    if values.len() < 4 {
        return Err(format!("{} 項だけでは、続きの規則が 1 つに決まりません（{written}）。{}4 項目からも書くか", values.len(), candidates(values)));
    }
    match list_rule(values) {
        Ok(r) => {
            let k0 = start.unwrap_or(r.k0);
            let e = tidy(r.family.expr(Index { a: 1, b: -k0 }, &Expr::Var(k.into())));
            // 階乗なども書ける、厳密値の式の文で
            let letter = (k, crate::exact::term::Term::Sym(k.into()), crate::exact::assume::Props::NATURAL);
            let t = crate::complex_rows::term_of(&e, &[letter], &Default::default()).map(|t| crate::exact::latex::to_engine(&t)).map_err(|_| format!("{written} の規則の式を書けません。"))?;
            Ok((k0, t, show::plain(&e)))
        }
        Err(_) => Err(format!("書いた {} 項（{written}）に合う型（等差・等比・べき・階乗・くり返し・2 次と 3 次の多項式）がないので、続きを決められません。", values.len())),
    }
}

/// 3 項に合う、続きの違う規則の例（「2 倍ずつなら次は 8、差が 1 ずつ増えるなら次は 7。」）
fn candidates(values: &[f64]) -> String {
    let [a, b, c] = values else { return String::new() };
    let show = |v: f64| show::plain(&Q::from_f64(v).map(fit::q_expr).unwrap_or(Expr::Num(v)));
    let mut out: Vec<(f64, String)> = Vec::new();
    if *a != 0.0 && *b != 0.0 && (b / a - c / b).abs() < 1e-12 * (b / a).abs() {
        out.push((c * c / b, format!("{} 倍ずつなら次は {}", show(b / a), show(c * c / b))));
    }
    let (d, e) = (c - b, b - a);
    out.push((c + 2.0 * d - e, format!("差が {} ずつ増えるなら次は {}", show(d - e), show(c + 2.0 * d - e))));
    if (a + b - c).abs() < 1e-12 {
        out.push((b + c, format!("前の 2 項の和なら次は {}", show(b + c))));
    }
    out.dedup_by(|x, y| (x.0 - y.0).abs() < 1e-12);
    if out.len() < 2 {
        return String::new();
    }
    format!("例えば、{} です。", out.into_iter().map(|x| x.1).collect::<Vec<_>>().join("、"))
}

/// 終わりの無いリスト `[1, 4, 9, …]` の規則（D10: 行にそれだけを書いたら点 (k, a_k) を描く）。読み方の文を残す
pub fn infinite_list(before: &[f64]) -> Result<ListRule, String> {
    let rule = list_rule(before)?;
    record(rule.reading(None));
    Ok(rule)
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
    /// 入れ子。前置き・周期・番号が進むかは、形だけで見つけた最初の読み方（値の読み方は [`nest::read`] が選び直す）。
    /// `end` は道のうち入れ子の段の数（`⋯x` の鎖の根より上）
    Nest { prefix: usize, period: usize, progressive: bool, end: usize },
    /// 入れ子の道はあるが、くり返しが 2 回に満たない（`√(2 + ⋯)`）
    Short,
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
pub(crate) fn children(e: &Expr) -> Vec<&Expr> {
    match e {
        Expr::Neg(a) => vec![a],
        Expr::Bin(_, a, b) => vec![a, b],
        Expr::Call(_, args) | Expr::Tuple(args) | Expr::List(args, ..) | Expr::Apply { args, .. } | Expr::Op { args, .. } => args.iter().collect(),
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
        Expr::List(..) => return (Kind::List, None),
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
        Some((prefix, period, progressive)) => (Kind::Nest { prefix, period, progressive, end: nest_end }, None),
        None if nest_end > 0 => (Kind::Short, None),
        None => (Kind::Unreadable, None),
    }
}

/// 道（穴が 1 つの節の列）の周期（2.4）: 前置き q 段のあと、周期 p = 1〜4 の形が 2 回以上（最後の周期は途中で切れてよい）。
/// 形は数を窓（何の数でもよい）にして比べる。返すのは (q, p, 窓の数が周期ごとに違うか)。
/// 前置きの段の数は計画では 0〜2 段だが、入れ子の外の式（`\sin(\cos(\tan(\sqrt{2+\sqrt{2+\cdots}})))`）も前置きに数えるので、上限なし
fn period(steps: &[(&Expr, usize)]) -> Option<(usize, usize, bool)> {
    let n = steps.len();
    for q in 0..n {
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
        (Expr::Num(_), Expr::Num(_)) | (Expr::Neg(_), Expr::Neg(_)) | (Expr::Tuple(_), Expr::Tuple(_)) | (Expr::List(..), Expr::List(..)) => true,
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
        // 入れ子の道はあるが、くり返しが 1 回だけ（EL3: 「もう 1 段」）
        assert_eq!(kind("sqrt(2+…)"), Kind::Short);
        assert_eq!(kind("1+((1)/(1+…))"), Kind::Short);
        assert_eq!(kind("…"), Kind::Unreadable);
    }

    #[test]
    fn classifies_nests() {
        let nest = |src: &str| match kind(src) {
            Kind::Nest { prefix, period, progressive, .. } => (prefix, period, progressive),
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
        assert!(matches!(parse("1+2+…+n").unwrap(), Expr::Binder { ref op, .. } if op == "sum"));
        assert!(matches!(parse("1*2*3…n").unwrap(), Expr::Binder { ref op, .. } if op == "prod"));
        // 入れ子は数列の極限（EL3）
        assert!(matches!(parse("sqrt(2+ sqrt(2+…))").unwrap(), Expr::Binder { ref op, .. } if op == "seqlim"));
        assert!(parse("f(x_1,…,x_(n))").unwrap_err().message.contains("引数の並びの … は使えません"));
        let m = parse("sqrt(2+…)").unwrap_err().message;
        assert!(m.contains("もう 1 段") && m.contains("2 回以上"), "{m}");
        // 同じ鎖に 2 つ（位置は 2 つ目の …）
        let e = parse("1+…+n+…").unwrap_err();
        assert!(e.message.contains("1 つにして"), "{e}");
        assert_eq!(e.pos, 6);
        // 小数のすぐ後ろ（循環小数。EL7 で分数の字句にする。くり返しの読めないものは誤り）
        assert_eq!(parse("0.333…"), parse("(1/3)"));
        assert_eq!(parse("0.333..."), parse("(1/3)"));
        assert!(parse("0.3…").unwrap_err().message.contains("くり返す桁"));
        // 誤りの位置は … の位置
        assert_eq!(parse("1+2+…").unwrap_err().pos, 4);
    }

    /// 書き直した Σ・Π の LaTeX（読み方の文の明示の形）
    fn rewritten(src: &str) -> String {
        let _ = take_readings();
        parse(src).unwrap_or_else(|e| panic!("{src}: {e}"));
        let r = take_readings();
        assert_eq!(r.len(), 1, "{src}: {r:?}");
        r[0].rewritten.clone()
    }

    fn reading(src: &str) -> String {
        let _ = take_readings();
        parse(src).unwrap_or_else(|e| panic!("{src}: {e}"));
        reading_line(&take_readings())
    }

    fn refusal(src: &str) -> String {
        match parse(src) {
            Ok(e) => panic!("{src}: 誤りにならない {e:?}"),
            Err(e) => e.message,
        }
    }

    #[test]
    fn rewrites_whole_rows_only() {
        // まるごとの式は、画面のボタン用の明示の形（last_rewritten）が出る。一部だけ・2 つ以上の … は出ない
        let last = |src: &str| {
            let _ = take_readings();
            parse(src).unwrap_or_else(|e| panic!("{src}: {e}"));
            let _ = take_readings();
            last_rewritten()
        };
        assert_eq!(last("1+2+…+n"), r"\sum_{k=1}^{n}k");
        assert_eq!(last("2*(1+1/2+1/4+…)"), "");
        assert_eq!(last("(1+2+…+3)*(1+3+…+9)"), "");
        // 自分に似た入れ子は漸化式・初項・極限の 3 行。座標を使う入れ子・番号が進む入れ子は出さない
        assert_eq!(last("sqrt(2+sqrt(2+sqrt(2+…)))"), "a_{n+1}=\\sqrt{2+a_{n}}\na_{0}=0\n\\lim_{n\\to\\infty}a_{n}");
        assert_eq!(last("x^(x^(x^(…)))"), "");
        assert_eq!(last("1+2*(1+3*(1+4*(1+…)))"), "");
    }

    #[test]
    fn candidates_of_ambiguous_terms() {
        let _ = take_candidates();
        let _ = refusal("1+1+1/2+…");
        let c = take_candidates();
        assert!(c.len() >= 2, "{c:?}");
        assert!(c.iter().all(|(label, rewritten)| label.starts_with("次が ") && rewritten.starts_with(r"\sum_")), "{c:?}");
        assert!(take_candidates().is_empty());
        // 行の一部だけが決まらない鎖のときは、候補を出さない（押すと、まわりの式が消える）
        let _ = refusal("2*(1+1+1/2+…)");
        assert!(take_candidates().is_empty());
    }

    #[test]
    fn rewrites_terms() {
        // 等差（D4 の例外: 終わりがあって 2 項）・等比・べき
        assert_eq!(rewritten("1+2+…+n"), r"\sum_{k=1}^{n}k");
        assert_eq!(rewritten("1+2+4+…+64"), r"\sum_{k=0}^{6}2^{k}");
        assert_eq!(rewritten("1^(2)+2^(2)+…+10^(2)"), r"\sum_{k=1}^{10}k^{2}");
        assert_eq!(rewritten("1+3+5+…+(2n-1)"), r"\sum_{k=1}^{n}\left(2k-1\right)");
        assert_eq!(rewritten("1+3+5+…+(2n+1)"), r"\sum_{k=0}^{n}\left(2k+1\right)");
        assert_eq!(rewritten("1+2+4+…+2^(n)"), r"\sum_{k=0}^{n}2^{k}");
        assert_eq!(rewritten("x+x^(2)+…+x^(n)"), r"\sum_{k=1}^{n}x^{k}");
        assert_eq!(rewritten("1+…+n"), r"\sum_{k=1}^{n}k");
        // 無限: 等比・符号の交互（まとめない）・2.3 の 5 の始まりのずらし
        assert_eq!(rewritten("1+((1)/(2))+((1)/(4))+…"), r"\sum_{k=0}^{\infty}\frac{1}{2^{k}}");
        assert_eq!(rewritten("1-((1)/(3))+((1)/(5))-…"), r"\sum_{k=0}^{\infty}\frac{\left(-1\right)^{k}}{2k+1}");
        assert_eq!(rewritten("1-1+1-1+…"), r"\sum_{k=0}^{\infty}\left(-1\right)^{k}");
        assert_eq!(rewritten("(1-((1)/(2^(2))))(1-((1)/(3^(2))))(1-((1)/(4^(2))))…"), r"\prod_{k=2}^{\infty}\left(1-\frac{1}{k^{2}}\right)");
        // 積・階乗
        assert_eq!(rewritten("1*2*3…n"), r"\prod_{k=1}^{n}k");
        // 先頭の項が型に合わない（x = x¹/1!）: 確かめの項に使う
        assert_eq!(rewritten("x-((x^(3))/(3!))+((x^(5))/(5!))-…"), r"\sum_{k=0}^{\infty}\frac{\left(-1\right)^{k}x^{2k+1}}{\left(2k+1\right)!}");
        // ウォリス（くり返しの族。項が 1 に近づくので 2 項ずつまとめる。D9）
        assert_eq!(rewritten("((2)/(1))*((2)/(3))*((4)/(3))*((4)/(5))…"), r"\prod_{k=1}^{\infty}\frac{2k}{2k-1}\cdot \frac{2k}{2k+1}");
        // 3 項でも（分子 2, 2, 4 は 2·k! でなく、くり返し）
        assert_eq!(rewritten("((2)/(1))*((2)/(3))*((4)/(3))…"), r"\prod_{k=1}^{\infty}\frac{2k}{2k-1}\cdot \frac{2k}{2k+1}");
        // 和の文字は項に無い名前
        assert_eq!(rewritten("k+k^(2)+k^(3)+…"), r"\sum_{j=1}^{\infty}k^{j}");
    }

    #[test]
    fn reading_lines() {
        assert_eq!(reading("1+((1)/(2))+((1)/(4))+…"), r"a_{k}=\frac{1}{2^{k}}\quad\left(k=0,1,2,\ldots\right)\quad\sum_{k=0}^{\infty}a_{k}");
        assert_eq!(reading("1+2+…+n"), r"a_{k}=k\quad\left(k=1,2,\ldots,n\right)\quad\sum_{k=1}^{n}a_{k}");
        assert!(reading("((2)/(1))*((2)/(3))*((4)/(3))*((4)/(5))…").contains("2 項ずつまとめた"));
    }

    #[test]
    fn refuses_unreadable_terms() {
        // D4: 終わりの無い 2 項
        let m = refusal("1+((1)/(2))+…");
        assert!(m.contains("3 項以上"), "{m}");
        assert!(m.contains("等差なら次は 1/3") && m.contains("等比なら次は 1/4"), "{m}");
        // D8: … の前の符号
        let m = refusal("1-((1)/(3))+((1)/(5))+…");
        assert!(m.contains("… の前の + は、次の項 −1/7 の符号と合いません"), "{m}");
        // 最後の項が並びに入らない
        let m = refusal("1+2+4+…+63");
        assert!(m.contains("最後の項 63 は並び 1, 2, 4, … に入りません"), "{m}");
        // どの族にも合わない
        assert!(refusal("2+3+5+7+11+…").contains("規則を読み取れません"));
        // 積の中の ÷
        assert!(refusal("1*2/3*4…n").contains("÷"));
    }

    #[test]
    fn lists() {
        let _ = take_readings();
        assert_eq!(list_items(&[1.0], &[5.0]).unwrap(), vec![1.0, 2.0, 3.0, 4.0, 5.0]);
        assert_eq!(list_items(&[1.0, 3.0], &[9.0]).unwrap(), vec![1.0, 3.0, 5.0, 7.0, 9.0]);
        assert!(take_readings().is_empty(), "今の等差のリストは読み方の文なし");
        assert_eq!(list_items(&[1.0, 4.0, 9.0], &[100.0]).unwrap().len(), 10);
        assert_eq!(reading_line(&take_readings()), r"a_{k}=k^{2}\quad\left(k=1,2,\ldots,10\right)");
        assert_eq!(list_items(&[1.0, 2.0, 4.0], &[64.0]).unwrap(), vec![1.0, 2.0, 4.0, 8.0, 16.0, 32.0, 64.0]);
        assert!(list_items(&[1.0, 2.0, 4.0], &[63.0]).unwrap_err().contains("最後の値 63"));
        assert!(list_items(&[1.0, 4.0, 9.0], &[]).unwrap_err().contains("終わりの無いリスト"));
        assert!(list_items(&[2.0, 3.0, 5.0, 7.0, 11.0], &[]).unwrap_err().contains("規則を読み取れません"));
        assert!(list_rule(&[2.0, 3.0, 5.0, 7.0, 11.0]).unwrap_err().contains("規則を読み取れません"));
        assert!(list_rule(&[1.0, 2.0, 4.0, 8.0, 16.0, 31.0]).unwrap_err().contains("規則を読み取れません"));
        // 上限なし（D15）
        assert_eq!(list_items(&[1.0], &[100_000.0]).unwrap().len(), 100_000);
        let r = infinite_list(&[1.0, 4.0, 9.0]).unwrap();
        assert_eq!((r.k0, r.value(3)), (1, 9.0));
        let r = infinite_list(&[1.0, 2.0]).unwrap();
        assert_eq!((r.k0, r.value(5)), (1, 5.0));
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
