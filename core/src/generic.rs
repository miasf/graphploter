//! 一般の定義（文書 29）: 引数に関数・点・集合・関係を取る定義 `T(f,x)=f(f(x))+1`・`B(d,c,r)=⦃p∣d(p,c)<r⦄` を、呼び出しごとに
//! **ふつうの定義**へ具体化する。`y=T(g,x)` は、隠れた定義 `{Tǀgǀǀ}(x)=g(g(x))+1` を作って `y={Tǀgǀǀ}(x)` と読む。
//!
//! - 入口は [`open`]。定義の行の全部と、これから読む行の文を書き換える（`lib.rs` の `take_definitions` と、厳密値の入口）。
//!   一般の定義が 1 つも無ければ、何も変えずにすぐ帰る
//! - 引数の**種類**は [`kinds::KINDS`] の表に 1 項目ずつ。この本体は種類を知らない（新しい種類は表に足すだけ）
//! - 具体化は渡した「形」だけで分ける。数は引数のまま残すので、スライダーを動かしても定義の数も GLSL も変わらない
//! - 渡した名前と、本体の束縛の変数（Σ の添字・⦃x∣…⦄ の x）がぶつかれば、本体の側を付け替える（[`body`]）
//! - 渡した文の中に、呼び出した所だけの文字（`P(g,[0,r])` の r）があれば、具体化した定義の引数に足す
//! - 使った定義の名前（[`origins`]）と見せる名前（[`shown`]）は、隠れた名前からもとの名前に戻す
//! - テストは `core/tests/general_arguments.rs`

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

use crate::eval::Params;
use crate::parser::{Rel, Tok};

pub(crate) mod atoms;
pub(crate) mod body;
mod columns;
pub(crate) mod dependent;
pub(crate) mod edges;
mod fields;
mod forms;
mod kinds;
pub(crate) mod laws;
pub(crate) mod letters;
mod maps;
pub(crate) mod members;
pub(crate) mod projective;
mod points;
pub(crate) mod related;
mod statements;

pub(crate) use body::{written, Scan};
use kinds::{Kind, Taken, KINDS};

/// 隠れた名前の区切り（英字の仲間なので、`{…}` の名前に入る。利用者は打てない）
pub(crate) const MARK: char = 'ǀ';
/// 具体化の数と、入れ子の深さの上限（自分を大きくしながら呼ぶ定義で終わらなくなるのを止める）
const LIMIT: usize = 256;
const DEPTH: usize = 32;
/// 集合の名前の表に入れる、`0=∅` の行がある印
const ZERO: &str = "0";

/// 一般の定義 1 つ
struct Template {
    name: String,
    params: Vec<String>,
    /// 1 つ目の括弧の引数の数（`D(f)(x)=…` は 1。括弧が 1 つなら `params.len()`）
    first: usize,
    body: Scan,
    /// 定義の行の文
    line: String,
    /// 引数ごとの、種類の表の項目ごとの「この種類で使われている」
    slots: Vec<Vec<bool>>,
    /// 引数ごとの、使われ方だけで数でないと分かる（1 つでもあれば、渡していなくても、数の関数として描かない）
    firm: Vec<bool>,
    /// 引数ごとの、関数に渡しているだけ `f(x)` で、点とは限らない（説明では数と言う）
    loose: Vec<bool>,
    /// 番号で成分を使う関数に、引数だけの式 `N(a-b)` を渡している（どれかの引数は、数でない）
    needs: bool,
    /// 文の定義 `P(x):⇔…`（文書 31 の LF4。[`statements`]）
    states: bool,
}

impl Template {
    fn curried(&self) -> bool {
        self.first < self.params.len()
    }

    /// 書き方だけで一般の定義と分かるか
    fn sure(&self) -> bool {
        self.states || self.needs || self.curried() || self.firm.contains(&true)
    }

    /// 点を元に書く集合 `⦃p∣d(p,c)<r⦄` で、点か数かが引数で決まるか（数だけを渡しても具体化する）
    fn ball(&self) -> bool {
        let single = |k: usize| self.body.tok(k) == Some(&Tok::Sym('⦃')) && matches!(self.body.tok(k + 1), Some(Tok::Var(_))) && self.body.tok(k + 2) == Some(&Tok::Sym('∣'));
        (0..self.params.len()).any(|j| points::takes_point(self, j)) && (0..self.body.len_tokens()).any(single)
    }
}

/// 具体化した定義
struct Made {
    /// 定義の行（数の式で引数が残らなければ、呼び出した所へ直に入れる文）
    text: Option<String>,
    inline: bool,
    origins: Vec<String>,
}

/// 式の一覧から分かる名前と、作った定義
pub(crate) struct World<'a> {
    params: &'a Params,
    /// 式の一覧の行（形式の名前を引く。文書 39）
    lines: Vec<String>,
    templates: BTreeMap<String, Template>,
    /// 値が関数の名前（`g(x)=…`・`h=f+g`・矢印の写像・具体化した定義）
    pub(crate) functions: BTreeSet<String>,
    /// 引数の数の分かる関数
    arity: BTreeMap<String, usize>,
    /// 集合の名前（集合の族 `B(r)` の B も。使うときは括弧つき）
    pub(crate) sets: BTreeSet<String>,
    /// 行列の名前（`A=⟦…⟧`・`B=A^(T)`）
    matrices: BTreeSet<String>,
    /// 数列の名前（`a_(n)=…` の a）
    pub(crate) sequences: BTreeSet<String>,
    /// 点の名前と、成分の数
    points: BTreeMap<String, usize>,
    /// 値が点の関数: 引数と、成分の式
    tuples: BTreeMap<String, (Vec<String>, Vec<String>)>,
    /// 式の一覧が決めている名前の全部（スライダーを除く）
    pub(crate) defined: BTreeSet<String>,
    made: BTreeMap<String, Made>,
    /// 作った順（定義の行の並び）
    order: Vec<String>,
    /// 具体化で渡された一般の定義の名前
    called: BTreeSet<String>,
    depth: usize,
    /// 渡した関数の累乗 g² を、値の累乗 g(x)² と読んだ
    squared: bool,
    /// 関係の行（点どうしの比べを開くため。文書 42）
    related: Vec<related::Related>,
}

/// 引数 1 つの具体化
enum Slot {
    /// 数: 具体化した定義の引数に残る
    Number(String),
    /// 種類の表の項目が受けた
    Taken(Taken),
}

/// 一般の定義の行の説明（描く所が使う。[`definition`]）
#[derive(Clone)]
pub(crate) struct Info {
    pub name: String,
    /// 引数の名前と、種類（数なら None）
    pub params: Vec<(String, Option<&'static Kind>)>,
    pub first: usize,
    /// 文の定義か
    pub states: bool,
    /// 引数の無い文の定義 `P:⇔…` の、定義を全部展開した文
    pub text: Option<String>,
    /// 2 つの点の間の 0・1 の値の定義 `e(p,q)=φ(p)⊕φ(q)` の、点 (x, y)・(z, w) での値の文と、頂点の値かもしれない関数の (x, y) での文（[`edges`]）
    pub edge: Option<(String, Option<String>)>,
}

#[derive(Default)]
struct Memory {
    /// 名前 → もとの名前（隠れた定義と、書き換えた行の定義）
    origins: BTreeMap<String, Vec<String>>,
    /// 行の文そのものが使った名前（引数が残らず、直に入れた定義）
    row: Vec<String>,
    /// 一般の定義の行の文 → 説明
    lines: BTreeMap<String, Info>,
    /// 行の文が、文の定義を使った
    stated: bool,
}

thread_local! {
    static MEMORY: RefCell<Memory> = RefCell::new(Memory::default());
}

/// 文の中に、名前 `name` が出てくるか（字句で見る）
pub(crate) fn uses(text: &str, name: &str) -> bool {
    Scan::new(text).is_some_and(|s| s.uses(name).next().is_some())
}

/// 隠れた名前か
pub(crate) fn hidden(name: &str) -> bool {
    name.contains(MARK)
}

/// 隠れた名前の、見せる名前（もとの定義の名前）
pub(crate) fn shown(name: &str) -> &str {
    name.split(MARK).next().unwrap_or(name)
}

/// 使った定義の名前を、利用者の書いた名前に戻す
pub(crate) fn origins(names: Vec<String>) -> Vec<String> {
    MEMORY.with(|m| {
        let m = m.borrow();
        if m.origins.is_empty() && m.row.is_empty() {
            return names;
        }
        let mut out: Vec<String> = Vec::new();
        let mut add = |n: &String| {
            let n = edges::written_by_user(n).unwrap_or(n);
            if !hidden(n) && !out.iter().any(|o| o == n) {
                out.push(n.to_string());
            }
        };
        for n in names.iter().chain(&m.row) {
            add(n);
            m.origins.get(n).into_iter().flatten().for_each(&mut add);
        }
        out
    })
}

/// これから読む行が、文の定義 `P(x):⇔…` を使った行か（∀・∃ の無い `P(3)` も、文として真偽を答える）
pub(crate) fn stated() -> bool {
    MEMORY.with(|m| m.borrow().stated)
}

/// 行の文が、使われ方から一般の定義と分かる行なら、その説明
pub(crate) fn definition(line: &str) -> Option<Info> {
    MEMORY.with(|m| m.borrow().lines.get(line.trim()).cloned())
}

/// 式の一覧の行 `src`（`\n` 区切り）と、これから読む行の文 `rows` の、一般の定義の呼び出しを具体化する。返すのは書き換えた `src`
/// （変わらなければ None）。行の文の中の誤りは Err（一覧のほかの行の誤りは、その行を読むときに出る）
pub fn open(src: &str, rows: &mut [String], params: &Params) -> Result<Option<String>, String> {
    // 直し続けても終わらない書き間違いは、そこまでの形で読む（読めない理由は、行を読む所が言う）
    let Some(_rewriting) = crate::depth::Rewriting::enter() else { return Ok(None) };
    if let Some(read) = crate::textbook::endless::sequences_first(src, rows)? {
        return Ok(Some(open(&read, rows, params)?.unwrap_or(read)));
    }
    crate::row_hints::factor_without_a_row(src, rows)?;
    // 場合分けの条件 (x,y)≠(0,0) を、成分の条件に
    let conditions = crate::textbook::tuple_conditions::opened;
    if src.contains("@cases(") || rows.iter().any(|r| r.contains("@cases(")) {
        for r in rows.iter_mut() {
            if let Some(t) = conditions(r) {
                *r = t;
            }
        }
        let lines: Vec<Option<String>> = src.lines().map(conditions).collect();
        if lines.iter().any(Option::is_some) {
            let read = src.lines().zip(lines).map(|(l, t)| t.unwrap_or_else(|| l.to_string())).collect::<Vec<_>>().join("\n");
            return Ok(Some(open(&read, rows, params)?.unwrap_or(read)));
        }
    }
    // 集合の上の最大 max_D f
    crate::textbook::best_over::named(src, rows, params);
    // 行列を添字に付けた写像の名前 T_A(x)=Ax、数列の名前 e=(1,0,0,…)（作用素の行が T・e を読む前に）
    if let Some(read) = crate::textbook::named_subscripts::open(src, rows).or_else(|| columns::sequence_e(src, rows)) {
        return Ok(Some(open(&read, rows, params)?.unwrap_or(read)));
    }
    // 二重数・汎関数の定義の極限などの、数の文字と読むと意味の変わる行
    if let Some(read) = crate::derivatives::ahead(src, rows, params)? {
        return Ok(Some(open(&read, rows, params)?.unwrap_or(read)));
    }
    // 平面の写像 r(x,y)=… の ⟨r⟩（番号の群 ⟨2⟩・置換の群と読む前に）
    if let Some(read) = crate::textbook::generated_maps::single(src, rows) {
        return Ok(Some(open(&read, rows, params)?.unwrap_or(read)));
    }
    // 複素解析の、行どうしで決まる書き方（c_{-1}・調和共役・℘ など）
    if let Some(read) = crate::complex_rows::open(src, rows, params)? {
        return Ok(Some(open(&read, rows, params)?.unwrap_or(read)));
    }
    // 2 つの番号の漸化式・作用素 D・離散フーリエ変換・min max などの、教科書の細かい記法
    if let Some(read) = crate::textbook::short_rows::open(src, rows, params)? {
        return Ok(Some(crate::textbook::short_rows::again(|| open(&read, rows, params))?.unwrap_or(read)));
    }
    // ∂f/∂x(1,5) の x が何番目の引数かを、f の行の引数の名前で決める（文書 41 の CG2）
    if let Some(read) = crate::derivatives::argument_names(src, rows, params)? {
        return Ok(Some(open(&read, rows, params)?.unwrap_or(read)));
    }
    // 矢印で並べた写像 f:X→Y, a↦1, b↦2 を、宣言と値の行に
    if let Some(read) = crate::textbook::value_tables::split(src, rows) {
        return Ok(Some(open_structures(&read, rows, params)?.unwrap_or(read)));
    }
    open_structures(src, rows, params)
}

/// [`open`] の、矢印の並びを分けた後: 群・環の行
fn open_structures(src: &str, rows: &mut [String], params: &Params) -> Result<Option<String>, String> {
    // H ≤ G・G ↷ X の行があれば、同じ G = ℤ/nℤ でも群として使っている。G/H・|X/G| は、群の読みが先
    if src.lines().chain(rows.iter().map(String::as_str)).any(crate::groups::as_group) {
        let read = crate::groups::open(src, rows, params)?;
        let src = read.as_deref().unwrap_or(src);
        let ringed = crate::rings::open(src, rows, params)?;
        let src = ringed.as_deref().unwrap_or(src);
        return Ok(open_letters(src, rows, params)?.or_else(|| (read.is_some() || ringed.is_some()).then(|| src.to_string())));
    }
    // 環・体・加群の行（文書 42 の ST8）
    if let Some(read) = crate::rings::open(src, rows, params)? {
        return Ok(Some(open_groups(&read, rows, params)?.unwrap_or(read)));
    }
    open_groups(src, rows, params)
}

/// [`open`] の、環の行を開いた後: 有限の群（文書 42 の ST5）。部分群・剰余類・準同型・作用の行を、答えの番号に
fn open_groups(src: &str, rows: &mut [String], params: &Params) -> Result<Option<String>, String> {
    if let Some(read) = crate::groups::open(src, rows, params)? {
        return Ok(Some(open_letters(&read, rows, params)?.unwrap_or(read)));
    }
    open_letters(src, rows, params)
}

/// [`open`] の、群の行を開いた後
fn open_letters(src: &str, rows: &mut [String], params: &Params) -> Result<Option<String>, String> {
    // 値を 1 つずつ書いた演算 a⋆a=b（文書 43 の OP3）を、決まりの式 1 つに
    if let Some(read) = crate::operations::entries::open(src, rows, params)? {
        return Ok(Some(open_elements(&read, rows, params)?.unwrap_or(read)));
    }
    open_elements(src, rows, params)
}

/// [`open`] の、値で決めた演算を直した後
fn open_elements(src: &str, rows: &mut [String], params: &Params) -> Result<Option<String>, String> {
    // 値を決めていない文字の元 {a,b,c}（文書 42 の ST1）を、互いに違う目印に
    let opened = match atoms::open(src, rows, params)? {
        Some(read) => open_tables(&read, rows, params).map(|o| Some(o.unwrap_or(read))),
        None => open_tables(src, rows, params),
    };
    opened.map_err(|e| atoms::shown(&e))
}

/// [`open`] の、文字の元を目印にした後: 写像の値の行 f(a)=1・f(b)=2 を表に
fn open_tables(src: &str, rows: &mut [String], params: &Params) -> Result<Option<String>, String> {
    match crate::textbook::value_tables::open(src, rows)? {
        Some(read) => Ok(Some(open_shorthand(&read, rows, params)?.unwrap_or(read))),
        None => open_shorthand(src, rows, params),
    }
}

/// [`open`] の、値の表を読んだ後: 教科書の短い書き方 T\sin・Log・w(u,v)=−w(v,u) を、定義のままの書き方に
fn open_shorthand(src: &str, rows: &mut [String], params: &Params) -> Result<Option<String>, String> {
    match crate::textbook::shorthand::open(src, rows, params)? {
        Some(read) => Ok(Some(open_operations(&read, rows, params)?.unwrap_or(read))),
        None => open_operations(src, rows, params),
    }
}

/// [`open`] の、値の表を読んだ後
fn open_operations(src: &str, rows: &mut [String], params: &Params) -> Result<Option<String>, String> {
    // 自分で決めた演算の宣言をそろえ、記号と添字の組ごとに分ける（文書 43）
    let opened = match crate::operations::open(src, rows, params)? {
        Some(read) => {
            let out = open_sums(&read, rows, params).map(|o| Some(o.unwrap_or(read)));
            also(crate::operations::origins(), Vec::new());
            out
        }
        None => open_sums(src, rows, params),
    };
    opened.map_err(|e: String| crate::operations::shown(&e))
}

/// [`open`] の、決めた演算をそろえた後
fn open_sums(src: &str, rows: &mut [String], params: &Params) -> Result<Option<String>, String> {
    // 確率積分の書き方と、宣言の無いブラウン運動（文書 41 の CG5）
    if let Some(src) = crate::views::stochastic::open(src, rows, params) {
        return Ok(Some(opened_marks(&src, rows, params)?.unwrap_or(src)));
    }
    opened_marks(src, rows, params)
}

/// [`open`] の、確率積分の書き方をそろえた後
fn opened_marks(src: &str, rows: &mut [String], params: &Params) -> Result<Option<String>, String> {
    // 関数を元とする空間の計算: 直交化・射影・作用素のノルム
    let read = crate::views::function_spaces::open(src, rows, params)?;
    match read {
        Some(src) => Ok(Some(opened_operators(&src, rows, params)?.unwrap_or(src))),
        None => opened_operators(src, rows, params),
    }
}

/// [`open`] の、関数の空間の行を開いた後
fn opened_operators(src: &str, rows: &mut [String], params: &Params) -> Result<Option<String>, String> {
    // 数列・多項式の作用素（文書 37 の LN7）
    let operators = crate::views::operators::open(src, rows, params)?;
    if let Some(src) = operators {
        return Ok(Some(open_functions(&src, rows, params)?.unwrap_or(src)));
    }
    open_functions(src, rows, params)
}

/// [`open`] の、作用素の行を開いた後
fn open_functions(src: &str, rows: &mut [String], params: &Params) -> Result<Option<String>, String> {
    // 自分で決めた微分・積分に渡した、式の決まっていない関数 p（文書 41 の D7）
    let marked = crate::derivatives::operators::prepare(src, rows, params);
    if let Some(src) = marked {
        return Ok(Some(open_marked(&src, rows, params)?.unwrap_or(src)));
    }
    open_marked(src, rows, params)
}

/// [`open`] の、決まっていない関数の行を足した後
fn open_marked(src: &str, rows: &mut [String], params: &Params) -> Result<Option<String>, String> {
    // 関数の並びの直交化は、内積 H を具体化する前に、内積の表に（文書 37 の LN6）
    let opened = crate::views::decompose::notation::open(src, rows, params);
    if let Some(src) = opened {
        return Ok(Some(open_marked(&src, rows, params)?.unwrap_or(src)));
    }
    // 条件で決めた写像 `y=g(x):⇔…`（文書 36 の RG5）を、ふつうの定義に
    match crate::implicit_maps::open(src, rows, params)? {
        None => ordinary(src, rows, params),
        Some(read) => Ok(Some(ordinary(&read, rows, params)?.unwrap_or(read))),
    }
}

/// [`open`] の、条件で決めた写像を定義に替えた後
fn ordinary(src: &str, rows: &mut [String], params: &Params) -> Result<Option<String>, String> {
    // 名前を付けた空間の、双対 V^∨ と宣言 f:V×V→ℝ（文書 40 の EA3）
    if let Some(read) = crate::exterior::named_spaces(src, rows)? {
        return Ok(Some(ordinary(&read, rows, params)?.unwrap_or(read)));
    }
    // 斉次座標の点 p=[1:3i:2]
    if let (Some(read), points) = projective::open(src, rows, params)? {
        let out = ordinary(&read, rows, params)?.unwrap_or(read);
        MEMORY.with(|m| m.borrow_mut().row.extend(points));
        return Ok(Some(out));
    }
    // 転置で書いた縦のベクトル u = (1, i)^T/√2
    let upright: Vec<Option<String>> = src.lines().map(columns::upright).collect();
    for r in rows.iter_mut() {
        if let Some(new) = columns::upright(r) {
            *r = new;
        }
    }
    if upright.iter().any(Option::is_some) {
        let read = src.lines().zip(upright).map(|(old, new)| new.unwrap_or(old.into())).collect::<Vec<String>>().join("\n");
        return Ok(Some(ordinary(&read, rows, params)?.unwrap_or(read)));
    }
    // 座標の式に付けた名前（f=x^2+y^2 の Δf）
    let (named, mut used) = fields::open(src, rows, params);
    let src = named.as_deref().unwrap_or(src);
    // 値が有限個の乱数の平均・写像の Df・行列の周回積分
    used.extend(laws::open(src, rows, params));
    let (mapped, more) = maps::open(src, rows, params)?;
    used.extend(more);
    let named = mapped.or(named.clone());
    let src = named.as_deref().unwrap_or(src);
    // 座標と同じ字の名前（z=3+4i・w=(3,4) の w_1）
    let (lettered, more) = letters::open(src, rows, params);
    used.extend(more);
    let lettered = lettered.or(named.clone());
    // 部分集合の大きさを返す定義 d(A,B)=|A△B| を、部分集合を動く文の中へ（文書 32 の BA12）
    used.extend(crate::value_logic::heads::counting(src, rows));
    // 付値 v_p(x)（文書 42 の ST9）。v_3(xy)=v_3(x)+v_3(y) を、性質で決める写像と読まないうちに
    let lettered = crate::textbook::padic::names(lettered.as_deref().unwrap_or(src), rows, params).or(lettered);
    let from = lettered.as_deref().unwrap_or(src);
    // 性質の行だけで決めた写像（文書 35 の DT3）を、導いた式の定義に
    let axioms = crate::axioms::open(from, rows, params)?;
    let spaces = linear(axioms.as_deref().unwrap_or(from), rows, params)?.or(axioms);
    let out = match spaces {
        None => textbook(from, rows, params)?,
        Some(read) => Some(textbook(&read, rows, params)?.unwrap_or(read)),
    };
    MEMORY.with(|m| m.borrow_mut().row.extend(used));
    Ok(out.or(lettered))
}

/// 外積代数の行（文書 40）と、部分空間・空間の間の写像の行（文書 37 の LN5）。
///
/// どちらも $V=\mathbb R^4$・$\dim V$・$V^*$・$\Lambda^2T$ を読む。外積だけの記号（∧・⊗・Λ）がどこかにあれば外積を先に、無ければ空間を先に見る。
/// 先に見た側で読めない行（$\Lambda^2A=-2$ のように写像を数と比べる行・$\dim V^*=n$ の文字の次元）は、もう片方が読めれば、そちらの答え
fn linear(src: &str, rows: &mut [String], params: &Params) -> Result<Option<String>, String> {
    // 平行体の大きさ |u∧v|・曲面の E=σ_s·σ_s
    if let Some(read) = crate::areas::open(src, rows, params) {
        return Ok(Some(linear(&read, rows, params)?.unwrap_or(read)));
    }
    // 大きい順の固有値 λ_1(H)・λ_{\min}(H)（文書 37 の LN8）
    if let Some(read) = crate::views::matrix_open::open(src, rows, params) {
        return Ok(Some(linear(&read, rows, params)?.unwrap_or(read)));
    }
    if let Some(read) = crate::views::conditions::open(src, rows, params) {
        return Ok(Some(linear(&read, rows, params)?.unwrap_or(read)));
    }
    // 大きさが文字の行列の Pf(K_{2n})・tr Λ^k K_n（文書 40）
    let families = crate::family::wedge::open(src, rows, params)?;
    if let Some(read) = families {
        return Ok(Some(linear(&read, rows, params)?.unwrap_or(read)));
    }
    type Open = fn(&str, &mut [String], &Params) -> Result<Option<String>, String>;
    let wedge = src.lines().chain(rows.iter().map(String::as_str)).any(crate::exterior::strong) || crate::exterior::clifford_page(src, rows, params);
    let order: [Open; 2] = if wedge { [crate::exterior::open, crate::space::open] } else { [crate::space::open, crate::exterior::open] };
    let before = rows.to_vec();
    let first = match order[0](src, rows, params) {
        Err(e) => {
            rows.clone_from_slice(&before);
            // det A の A が微分形式を成分に持つ行列なら、線形写像でない（文書 39 の WF7）
            let lines: Vec<&str> = src.lines().map(str::trim).chain(before.iter().map(String::as_str)).collect();
            if before.iter().all(|r| crate::forms::matrix::ours(r.trim(), &lines, params)) {
                return Ok(None);
            }
            let out = order[1](src, rows, params);
            return if out.is_ok() && rows != before.as_slice() { out } else { Err(e) };
        }
        r => r?,
    };
    Ok(order[1](first.as_deref().unwrap_or(src), rows, params)?.or(first))
}

/// 教科書の書き方（終わりの無い列挙など。文書 34）を、今までの形に
fn textbook(src: &str, rows: &mut [String], params: &Params) -> Result<Option<String>, String> {
    let Some(read) = crate::textbook::open(src, rows, params)? else { return declared(src, rows, params) };
    let before = rows.to_vec();
    let out = declared(&read, rows, params)?.unwrap_or(read);
    crate::textbook::follow(&before, rows);
    Ok(Some(out))
}

/// [`open`] の、代数の行と一般の定義の所
fn declared(src: &str, rows: &mut [String], params: &Params) -> Result<Option<String>, String> {
    // 代数の行 K=(D,gcd,lcm,…)・x∧_(K)y（文書 32 の BA2）: 演算を隠れた定義にしてから、呼び出しを具体化し、使う所を書き直す
    let Some(read) = crate::algebra::declare(src, rows, params) else { return instantiated(src, rows, params) };
    let opened = instantiated(&read, rows, params)?.unwrap_or(read);
    let done = crate::algebra::rewrite(&opened, rows, params)?;
    Ok(Some(done.unwrap_or(opened)))
}

/// 隠れた定義 `names` の、もとの名前と、これから読む行が使った名前を足す
pub(crate) fn also(names: Vec<(String, Vec<String>)>, row: Vec<String>) {
    MEMORY.with(|m| {
        let mut m = m.borrow_mut();
        for (n, from) in names {
            m.origins.entry(n).or_default().extend(from);
        }
        m.row.extend(row);
    });
}

fn instantiated(src: &str, rows: &mut [String], params: &Params) -> Result<Option<String>, String> {
    // {0,1}^n の元を 1 つの文字で受ける定義 L(v)=f(v)-f(v⊕e_1) は、成分ごとの引数に（文書 32 の BA12）
    if let Some(src) = crate::value_logic::heads::flatten(src, rows, params) {
        return Ok(Some(paired(&src, rows, params)?.unwrap_or(src)));
    }
    paired(src, rows, params)
}

fn paired(src: &str, rows: &mut [String], params: &Params) -> Result<Option<String>, String> {
    // y=x^3 の行の y の導関数 dy/dx・y'(2)
    dependent::rewrite(src, rows, params)?;
    let Some(src) = edges::rewrite(src, rows, params) else { return pointed(src, rows, params) };
    Ok(Some(pointed(&src, rows, params)?.unwrap_or(src)))
}

fn pointed(src: &str, rows: &mut [String], params: &Params) -> Result<Option<String>, String> {
    // 下付きの文字の値が分かる関数の族 γ_a(t)・g_v(t) の行は、その値の関数
    if let Some((src, names)) = members::open(src, rows, params)? {
        let out = by_argument(&src, rows, params)?.unwrap_or(src);
        also(names, Vec::new());
        return Ok(Some(out));
    }
    by_argument(src, rows, params)
}

fn by_argument(src: &str, rows: &mut [String], params: &Params) -> Result<Option<String>, String> {
    let Some(src) = indexed(src, rows, params) else { return opened(src, rows, params) };
    Ok(Some(opened(&src, rows, params)?.unwrap_or(src)))
}

thread_local! {
    /// 添字と丸括弧の両方の引数で定義した名前（[`indexed`]）
    static INDEXED: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

/// 1 つ目の引数を添字に書く名前か（説明に B_r(a) と出す）
pub(crate) fn by_index(name: &str) -> bool {
    INDEXED.with(|v| v.borrow().iter().any(|n| n == name))
}

/// 半径を添字に書く集合 `B_(r)(a)=⦃…⦄`（開球など。文書 30 の NX2）は、`B(r)(a)=⦃…⦄` と同じ定義。同じ名前の別の定義があれば、そのまま
fn indexed(src: &str, rows: &mut [String], params: &Params) -> Option<String> {
    INDEXED.with(|v| v.borrow_mut().clear());
    let text = |l: &str| l.contains('⦃') && (l.contains("_(") && l.contains(")(") || l.starts_with("{bar_"));
    // 点を受け取る関数 R_(a)(x)=x-⌊x-a(1,1)⌋ も。数の関数の列 f_(n)(x)=x^n は、今までの道が読む
    let vector = |l: &str| l.contains("_(") && l.contains(")(") && l.contains('=') && !l.contains('⦃');
    let all = || src.lines().chain(rows.iter().map(String::as_str)).map(str::trim);
    if !all().any(|l| text(l) || vector(l)) {
        return None;
    }
    let mut names: Vec<String> = all().filter(|l| text(l)).filter_map(|l| Scan::new(l)?.indexed_head()).collect();
    names.extend(all().filter(|l| vector(l)).filter_map(|l| {
        let s = Scan::new(l)?;
        let (name, args, from) = s.indexed_function()?;
        let body = Scan::new(&s.from(from))?;
        args.iter().any(|x| kinds::beside(&body, x)).then_some(name)
    }));
    names.extend(members::by_point(&all().collect::<Vec<_>>(), params));
    names.retain(|n| crate::expand::definable(n) && !params.contains_key(n) && !all().any(|l| left_name(l).is_some_and(|m| m == *n)));
    if names.is_empty() {
        return None;
    }
    let put = |l: &str| Scan::new(l).and_then(|s| s.index_as_argument(&names)).unwrap_or_else(|| l.to_string());
    let out = src.lines().map(|l| put(l)).collect::<Vec<_>>().join("\n");
    rows.iter_mut().for_each(|r| *r = put(r));
    INDEXED.with(|v| *v.borrow_mut() = names);
    Some(out)
}

fn opened(src: &str, rows: &mut [String], params: &Params) -> Result<Option<String>, String> {
    // 英字の並びの文の名前 `Cont(f,1)` を、1 つの名前に
    let names: Vec<String> = src.lines().chain(rows.iter().map(String::as_str)).filter_map(|l| statements::head_name(statements::split(l)?.0)).filter(|n| n.chars().count() > 1).collect();
    if !names.is_empty() {
        let new = statements::braced(src, &names);
        let mut own: Vec<String> = rows.iter().map(|r| statements::braced(r, &names)).collect();
        if new != src || own.iter().zip(rows.iter()).any(|(a, b)| a != b) {
            let out = opened(&new, &mut own, params)?;
            rows.clone_from_slice(&own);
            return Ok(Some(out.unwrap_or(new)));
        }
    }
    MEMORY.with(|m| {
        let mut m = m.borrow_mut();
        if !m.origins.is_empty() || !m.row.is_empty() || !m.lines.is_empty() || m.stated {
            *m = Memory::default();
        }
    });
    let mut lines: Vec<&str> = src.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
    let own: Vec<String> = rows.iter().map(|r| r.trim().to_string()).collect();
    lines.extend(own.iter().map(String::as_str).filter(|r| !r.is_empty() && !src.lines().any(|l| l.trim() == *r)));
    let listed = lines.len();
    let Some(mut world) = World::read(&lines, params) else {
        return if own.iter().any(|r| r.contains(statements::SIGN)) { Err(statements::SHAPE.into()) } else { Ok(None) };
    };
    for r in own.iter().filter(|r| r.contains(statements::SIGN) && !world.templates.values().any(|t| t.states && t.line == **r)) {
        let name = statements::head_name(r).unwrap_or_default();
        return Err(if world.templates.contains_key(&name) || world.defined.contains(&name) || params.contains_key(&name) {
            format!("{name} はほかの行で定義しています。別の名前にしてください")
        } else {
            statements::SHAPE.to_string()
        });
    }
    let mut out: Vec<String> = Vec::new();
    let mut origins: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for l in &lines[..listed] {
        // 文の定義は、使う所へ展開してあるので、ふつうの定義の表には要らない
        if world.templates.values().any(|t| t.states && t.line == *l) {
            continue;
        }
        let mut used = Vec::new();
        let text = match world.line(l, &mut used) {
            Ok(t) => t,
            Err(e) if own.iter().any(|r| r == l) => return Err(e),
            Err(_) => l.to_string(),
        };
        if let Some(name) = left_name(l).filter(|_| !used.is_empty()) {
            origins.insert(name, used);
        }
        out.push(text);
    }
    let mut row = Vec::new();
    for r in rows.iter_mut() {
        let new = world.line(r.trim(), &mut row)?;
        crate::textbook::follow_row(r.trim(), &new);
        *r = new;
    }
    if world.squared {
        rows.iter().for_each(|r| crate::textbook::tell(r, "渡した関数の累乗 g² は、値の累乗 g(x)² と読みました"));
    }
    // 辺の値の行（文書 32 の BA11）: 絵を描くための具体化も作っておく
    let mut edges: BTreeMap<String, (String, Option<String>)> = BTreeMap::new();
    for r in &own {
        let Some(name) = world.templates.values().find(|t| t.line == *r).map(|t| t.name.clone()) else { continue };
        if let Some(e) = world.edge(&name, &mut row) {
            edges.insert(r.clone(), e);
        }
    }
    for name in &world.order {
        let m = &world.made[name];
        if let (Some(t), false) = (&m.text, m.inline) {
            out.push(t.clone());
        }
        origins.insert(name.clone(), m.origins.clone());
    }
    let mut infos = world.infos();
    for r in &own {
        if let Some(i) = infos.get_mut(r).filter(|i| i.states && i.params.is_empty()) {
            let body = world.templates[&i.name].body.from(0);
            i.text = Some(world.text(&body, &[], &mut row)?);
        }
    }
    for (r, e) in edges {
        let Some(t) = world.templates.values().find(|t| t.line == r) else { continue };
        let plain = || Info { name: t.name.clone(), params: Vec::new(), first: t.first, states: false, text: None, edge: None };
        infos.entry(r).or_insert_with(plain).edge = Some(e);
    }
    // 関係を開いた印の名前は、関係の記号に戻す
    for r in &world.related {
        for n in row.iter_mut().chain(origins.values_mut().flatten()).filter(|n| **n == r.key) {
            *n = r.shown.clone();
        }
    }
    let stated = row.iter().any(|n| world.templates.get(n).is_some_and(|t| t.states));
    for (old, new) in own.iter().zip(rows.iter()) {
        if let Some(i) = infos.get(old).cloned() {
            infos.insert(new.clone(), i);
        }
    }
    MEMORY.with(|m| *m.borrow_mut() = Memory { origins, row, lines: infos, stated });
    Ok(Some(out.join("\n")))
}

/// 定義の行を、一般の定義を具体化してから入れる（[`open`] と [`crate::expand::install`]）
pub fn install(src: &str, rows: &mut [String], params: &Params) -> Result<crate::expand::Installed, String> {
    // スタックに入らない深さの行は読まない（どの段も、式を再帰で読むので、いちばん先に）。ほかの行がそうなら、その行だけを外す（その行の誤りは、その行を描くときに出る）
    rows.iter().try_for_each(|r| crate::depth::check(r))?;
    let shallow = src.lines().any(|l| crate::depth::check(l).is_err()).then(|| src.lines().filter(|l| crate::depth::check(l).is_ok()).collect::<Vec<_>>().join("\n"));
    let src = shallow.as_deref().unwrap_or(src);
    // 前に読んだ一覧の注を忘れる（答えの文が同じ行に、前の一覧の「上の 2 行を条件にしました」が付いていた）
    let _level = crate::unrelated_rows::entered(crate::derivatives::forget_told);
    // 教科書の文のままの主張は、文の部分ごとの答えから（worded.rs）
    if let Some(done) = crate::worded::open(src, rows, params) {
        return done;
    }
    // 書き終えていない行・打ち間違えた名前（unfinished.rs）。下の段が真偽や図の答えに替える前に
    if let Some(why) = rows.first().and_then(|r| crate::unfinished::refused_among(src, r, params)) {
        return Err(why);
    }
    let _names = crate::missing_rows::reading(src, rows.first());
    let sorted = crate::rephrased::ordered(src);
    let src = sorted.as_deref().unwrap_or(src);
    // くくっただけ・移項しただけで、ほかの段が別の意味に読む行（rephrased.rs）
    if let Some((src, row, why)) = (rows.len() == 1).then(|| crate::rephrased::open(src, &rows[0])).flatten() {
        rows[0].clone_from(&row);
        let out = install_as_written(&src, rows, params)?;
        crate::rephrased::late(&row, why);
        return Ok(out);
    }
    install_as_written(src, rows, params)
}

fn install_as_written(src: &str, rows: &mut [String], params: &Params) -> Result<crate::expand::Installed, String> {
    // 上の行で e=…・i=… と決めた文字は、ネイピア数・虚数単位でない（own_constants.rs）
    let named = crate::own_constants::open(src, rows, params);
    let src = named.as_deref().unwrap_or(src);
    // $x(u)=\cos u$ の下の $x''$ は u での微分（own_parameter.rs）
    let timed = crate::own_parameter::open(src, rows, params);
    let src = timed.as_deref().unwrap_or(src);
    // 使う名前より先に書いた定義は、その後ろで読む（definition_order.rs）
    let sorted = crate::definition_order::sorted(src, rows);
    let src = sorted.as_deref().unwrap_or(src);
    let freed = crate::case_check::unbound(src, rows);
    let src = freed.as_deref().unwrap_or(src);
    let given = rows.first().cloned();
    // 束縛された文字と同じ名前のスライダーと行・読めない行は、どの段にも見せない（unrelated_rows.rs）
    let (left, hidden) = crate::unrelated_rows::kept(src, rows, params);
    let src = left.as_deref().unwrap_or(src);
    let fewer = (!hidden.is_empty()).then(|| crate::unrelated_rows::without(params, &hidden));
    let params = fewer.as_ref().unwrap_or(params);
    let _reading = crate::derivatives::elsewhere::reading(rows);
    crate::views::any_letters::remember(src, rows);
    // 決めていない関数に掛けた作用素 (T_1(T_4f))(x) は、作用素の定義の式に開く
    if let Some(t) = rows.first().and_then(|r| crate::late::operators_opened(src, r, params)) {
        rows[0] = t;
    }
    // 読み方が 2 つ以上ある記号 (a,b)・A'・z^*・e … を、上の行と式の形から 1 つに決めた書き方に（meanings.rs）
    let meant = crate::meanings::open(src, rows, params);
    // 論理の区切りは書いた式で調べる。上線を ¬ に替えると、等式の右辺の ∧ まで文の区切りに見える。
    let written = (src, given.clone());
    // 一覧と自分の行を同じ表記で控える。元の表記で探すと、書き直した主張そのものが前提に残る。
    let given = if meant.src.is_some() { rows.first().cloned() } else { given };
    let read = meant.src.clone();
    let src = read.as_deref().unwrap_or(src);
    // 名前の種類だけを決める行 f:X→Y・「G は群」（declaration_rows.rs）。言葉の宣言を、ほかの段が読む条件の行に
    let (stated, spare) = crate::declaration_rows::open(src, rows, params);
    let out = match install_rows(stated.as_deref().unwrap_or(src), rows, params) {
        Ok(out) => out,
        Err(e) => match spare.as_ref().filter(|s| crate::declaration_rows::replaces(s, &e)) {
            // どの段も読まない宣言の行は、何を決めた行かを答える
            Some((told, _)) => {
                rows[0] = told.clone();
                install_rows("", rows, params)?
            }
            // くくっただけ・両辺を入れ替えただけで読めない行は、同じ意味の書き方で（rephrased.rs）
            None => {
                let Some((src, row)) = rows.first().zip(given.as_ref()).and_then(|(_, g)| crate::rephrased::instead(src, g, params)) else { return Err(e) };
                let mut own = [row];
                let out = install(&src, &mut own, params)?;
                rows[0] = std::mem::take(&mut own[0]);
                return Ok(out);
            }
        },
    };
    crate::meanings::remember(meant, rows.first(), params);
    crate::declaration_rows::remember(rows.first(), spare);
    crate::unchecked::remember(src, given.as_ref(), rows.first());
    crate::case_check::remember(src, given.as_ref(), rows.first());
    crate::rephrased::remember(src, given.clone(), rows.first());
    crate::second_reading::remember(src, given.clone(), rows.first(), params);
    crate::late::remember(src, given.clone(), rows.first());
    crate::consistent::remember(written.0, written.1, rows.first());
    crate::unrelated_rows::remember(src, given, rows.first(), hidden, params);
    Ok(out)
}

fn install_rows(src: &str, rows: &mut [String], params: &Params) -> Result<crate::expand::Installed, String> {
    // 使わない定義は、読み始める前に外す（下の段は、一覧を何十回も読み直す。関係の無い h(x)=… があると、x_i の x が決めた文字に見える）
    let needed = crate::needed_rows::kept(src, rows);
    let src = needed.as_deref().unwrap_or(src);
    // 成分を決めていないテンソル・場・形式の公式（any_tensor.rs）。番号の文字を、ほかの段が数と読む前に
    // 答えた行だけなら、ほかの行は読まない（自分の行が一覧に入っていると、F^*(α∧β)=F^*α∧F^*β を F の定義として何度も開く）
    let src = if crate::textbook::tensor_identities::open(src, rows, params) { "" } else { src };
    // σ=(1 2 3)∈S_3 の、書き添えた群
    let placed = src.lines().any(|l| crate::textbook::permutations::plain(l).is_some()).then(|| src.lines().map(|l| crate::textbook::permutations::plain(l).unwrap_or(l)).collect::<Vec<_>>().join("\n"));
    let src = placed.as_deref().unwrap_or(src);
    rows.iter_mut().for_each(|r| if let Some(t) = crate::textbook::permutations::plain(r).map(String::from) { *r = t });
    // n=1,2,3,… の行は、下の公式の条件 n∈ℕ（textbook/letter_conditions.rs）
    let counted = crate::textbook::letter_conditions::counted(src, rows);
    let src = counted.as_deref().unwrap_or(src);
    // 教科書で意味の決まった書き方（点 A(1,2)・R(θ)・g_a・交換子 [A,B]・転置の A'・一般逆行列 A⁺）。決めた行があれば、そちらで読む
    let pointed = crate::textbook::written_points::open(src, rows, params);
    let src = pointed.as_deref().unwrap_or(src);
    let rotated = crate::textbook::rotations::open(src, rows, params);
    let src = rotated.as_deref().unwrap_or(src);
    crate::textbook::subscripted_maps::open(src, rows, params);
    crate::textbook::parallel_vectors::open(src, rows, params);
    let matrices = crate::textbook::matrix_notations::open(src, rows, params);
    let src = matrices.as_deref().unwrap_or(src);
    let pseudo = crate::textbook::pseudo_inverses::open(src, rows, params);
    let src = pseudo.as_deref().unwrap_or(src);
    crate::derivatives::gradients(src, rows, params)?;
    // sin(2k+1)x は sin((2k+1)x)（angle_products.rs）
    let angled = crate::angle_products::open(src, rows);
    let src = angled.as_deref().unwrap_or(src);
    // y=x² の行がある一覧の ∫_0^1 y dx は、∫_0^1 y(x) dx（generic/edges.rs）
    let spelled = edges::spelled(src, rows, params);
    let src = spelled.as_deref().unwrap_or(src);
    // 数体・楕円関数・変分・写像度の公式（textbook/early_laws.rs）。自分の形の行だけを答えに替える
    let early = crate::textbook::early_laws::open(src, rows, params)?;
    let src = early.as_deref().unwrap_or(src);
    // 数学の性質を言葉で書いた行を、定義の式に（property_words.rs）。定義の式を打った行と同じ道を通すため、いちばん先に
    let worded = crate::property_words::open(src, rows, params)?;
    let src = worded.as_ref().map_or(src, |w| w.src.as_str());
    // 集合の条件の中の ∂f/∂x(x,y) は、条件の式を整理する段より先に開く
    let placed = if rows.iter().any(|r| r.contains('⦃') && r.contains("@argat(")) { crate::derivatives::argument_names(src, rows, params)? } else { None };
    let src = placed.as_deref().unwrap_or(src);
    // 基本群・ホモロジー群・同相などの、代数的位相の行（homotopy.rs）
    crate::homotopy::forget();
    let spaces = crate::homotopy::open(src, rows, params)?;
    let src = spaces.as_deref().unwrap_or(src);
    // ベクトルの微分方程式 r''=-r/|r|^3 と、その条件・解を使う行（vector_ode.rs）
    let moving = match crate::vector_ode::open(src, rows, params) {
        Ok(m) => m,
        // 決めていない文字の残る保存則など（textbook/motions.rs）
        Err(e) => {
            let Some(read) = crate::textbook::motions::instead(src, rows, params) else { return Err(e) };
            for (row, (t, notes)) in rows.iter_mut().zip(read) {
                crate::derivatives::told_ahead(&t, notes);
                *row = t;
            }
            Default::default()
        }
    };
    let src = moving.src.as_deref().unwrap_or(src);
    // 太字・矢印のベクトル a の、細字で書いた成分 a_1（vector_parts.rs）
    let parted = crate::vector_parts::open(src, rows, params);
    let src = parted.as_deref().unwrap_or(src);
    // 初項と規則を 1 行に並べた漸化式・ε_{123}=1（one_line_rules.rs）
    let ruled = crate::one_line_rules::open(src, rows, params);
    let src = ruled.as_deref().unwrap_or(src);
    // k・m を引数にした関数の族 P_n(k)（textbook/index_named_arguments.rs）
    let argued = crate::textbook::index_named_arguments::open(src, rows);
    let src = argued.as_deref().unwrap_or(src);
    // 1 つの項に 2 回出る番号の和（textbook/repeated.rs）
    let repeated = crate::textbook::repeated::open(src, rows, params);
    let src = repeated.as_ref().map_or(src, |r| r.0.as_str());
    // 不定積分を関数の集合として読む（antiderivatives.rs）。F(x)=∫f dx の行は、条件の行 F(0)=1 で定数を決めた式に
    let families = crate::antiderivatives::open(src, rows, params);
    let src = families.as_deref().unwrap_or(src);
    let declared = src;
    // 高い次元の宣言・球面・体積の書き方（high_rows.rs）
    let higher = crate::high_rows::open(src, rows, params);
    let src = higher.as_deref().unwrap_or(src);
    // 複素数の等式の、対数・偏角の平面での像の行（views/amoebas.rs）
    let marked = crate::views::amoebas::open(src, rows, params);
    let src = marked.as_deref().unwrap_or(src);
    // 決めていない行列の宣言 A,B∈M_2(ℝ) を使う行は、どの行列でもの文（matrix_letters.rs）
    let lettered = crate::matrix_letters::open(src, rows, params)?;
    let src = lettered.as_deref().unwrap_or(src);
    // 数の宣言 a,b∈ℝ の文字は、文の中では選んだ元の値にしない
    crate::matrix_letters::scalars::open(src, rows, params);
    // 1 行に並べた定義は 1 つずつの行に。組み込みの記号と同じ字の関数 π(x,y)=x は、ふつうの名前に
    crate::complex_rows::forget();
    if !crate::complex_rows::busy() {
        crate::textbook::endless::forget();
    }
    // 縮約の順とテンソルネットワークの行（tensors/networks.rs）。自分で答える行は番号に替える
    // （形の宣言 A∈ℝ^(50×3) も読むので、宣言の行を外す前の一覧で）
    let offer = crate::tensors::networks::open(declared, rows, params)?;
    // 添字の共有 D_I(d)・w(Y)・∏_p|x|_p（views/shared_index.rs）。テンソルを決める行は、ほかの段に見せない
    let (shared, held) = crate::views::shared_index::open(src, rows, params)?;
    let src = shared.as_deref().unwrap_or(src);
    // 特異点の集合 Sing(f)・名前だけの f, f_x と、書き直す前の行の文（views/singular.rs）
    let singular = crate::views::singular::open(src, rows, params);
    let src = singular.as_deref().unwrap_or(src);
    let written = rows.to_vec();
    // 番号の i'・ベクトル n の σ_n・成分の偏微分 ∂u_i/∂x_j（views/tensor_uses.rs）
    let indexed = crate::views::tensor_uses::open(src, rows, params);
    let src = indexed.as_ref().map_or(src, |x| x.0.as_str());
    // 乱数の分布を決める行 f_{X,Y}(x,y)=x+y (0≤x,y≤1)・p_X(k)=k/10 は、関数の族・集合の定義と読む前に
    // その前に、与えた確率で決まる事象・順序統計量・1 つずつ書いた確率の表・データの平均の記号（views/random/sheet.rs）
    let chances = crate::views::random::sheet::open(src, rows, params);
    let src = chances.as_ref().map_or(src, |c| c.src.as_str());
    let laws = crate::views::random::given::open(src, rows, params);
    let src = laws.as_deref().unwrap_or(src);
    let mapped = crate::textbook::spheres::open(src, rows);
    let src = mapped.as_deref().unwrap_or(src);
    let apart = crate::many_definitions::separated(src, rows, params);
    let src = apart.as_deref().unwrap_or(src);
    // 集合の書き方（添えた補集合・場合分けの列・平行移動・その場の合成など）を、もう読める文に
    let sets = crate::set_writings::open(src, rows, params)?;
    let src = sets.as_ref().map_or(src, |s| s.0.as_str());
    let own = crate::own_letters::open(src, rows, params);
    let src = own.as_ref().map_or(src, |o| o.src.as_str());
    // 写像から決まる計量の行 g=J^⊤J・g_{ij}=∂_iS·∂_jS を、成分の行に（DS・J を行列に開く前に）
    let induced = crate::derivatives::induced::open(src, rows, params);
    let src = induced.as_deref().unwrap_or(src);
    // 途中の値の名前 w_5・v_5'（座標・微分方程式の行と読む前に）
    let named = crate::derivatives::names(src, rows, params);
    let src = named.as_deref().unwrap_or(src);
    // 商の間の写像・位数・ℂ の商・組から作る数（views/quotient/sheet.rs）
    // 剰余類の群の間の写像の値・核・像（textbook/class_maps.rs）
    let ranged = crate::textbook::kernel_ranges::open(src, rows);
    let src = ranged.as_deref().unwrap_or(src);
    let sized = crate::textbook::letter_measures::open(src, rows, params);
    let src = sized.as_ref().map_or(src, |m| m.0.as_str());
    let placed = crate::textbook::coordinate_rows::open(src, rows, params);
    let src = placed.as_ref().map_or(src, |m| m.0.as_str());
    let generated = crate::textbook::ideals::open(rows);
    let mapped = crate::textbook::class_maps::open(src, rows, params);
    let src = mapped.as_ref().map_or(src, |m| m.0.as_str());
    let divided = crate::views::quotient::sheet::open(src, rows, params)?;
    let src = divided.as_deref().unwrap_or(src);
    // 変数の属する所の宣言 (z,w)∈ℂ²（declare.rs）: 定義の表ができてから、描く行を実の座標の式に
    let given = rows.to_vec();
    let plain = crate::declare::strip(src, params);
    let out = crate::declare::within(src, params, || install_opened(plain.as_deref().unwrap_or(src), rows, params))?;
    // 係数が動く方程式の根を追う行（views/braids.rs）は、宣言の書き直しより先に。ほかの行の書き直しは今までどおり
    let braid = given.first().and_then(|g| crate::views::braids::find(src, g, params));
    match (crate::declare::rewrite(src, &given, rows, params), braid) {
        (_, Some(text)) => rows[0] = text,
        // z ∈ ℂ の宣言の下の xz²+yz+1=0（x, y は宣言に無い）は、実数の (x, y) の平面の、重根をもつ所の図（views/root_shadow.rs）
        (Err(why), None) => rows[0] = crate::views::root_shadow::declared(src, given.first(), &why).ok_or(why)?,
        (done, None) => done?,
    }
    own.iter().flat_map(|o| &o.notes).for_each(|n| crate::expand::add_note(n));
    if let Some(note) = placed.as_ref().and_then(|m| m.1.as_ref()) {
        crate::expand::add_note(note);
    }
    if let Some(name) = sized.as_ref().and_then(|m| m.1) {
        crate::expand::add_note(&format!("長さで測りました（{} {}", crate::expand::screen_name(name.trim_matches(['{', '}'])), crate::textbook::letter_measures::NOTE));
    }
    if generated {
        crate::expand::add_note(crate::textbook::ideals::NOTE);
    }
    if mapped.is_some_and(|m| m.1) {
        crate::expand::add_note(crate::textbook::class_maps::NOTE);
    }
    if let Some(c) = &chances {
        c.notes.iter().for_each(|n| crate::expand::add_note(n));
        also(Vec::new(), c.uses.clone());
    }
    if let Some((_, told)) = &sets {
        let (sliders, defs): (Vec<String>, Vec<String>) = told.names.iter().cloned().partition(|n| params.contains_key(n));
        crate::expand::note_params(&sliders);
        also(Vec::new(), defs);
        told.notes.iter().for_each(|n| crate::expand::add_note(n));
    }
    if let Some(w) = &worded {
        let (sliders, defs): (Vec<String>, Vec<String>) = w.uses.iter().cloned().partition(|n| params.contains_key(n));
        crate::expand::note_params(&sliders);
        also(Vec::new(), defs);
    }
    if induced.is_some() || rows.iter().any(|r| r.starts_with("g(")) {
        crate::derivatives::induced::used().iter().for_each(|n| crate::expand::note_used(n));
    }
    crate::declare::joint::rewrite(rows, params)?;
    crate::views::singular::remember(&written, rows);
    crate::tensors::networks::settle(offer, rows);
    if let Some((_, told)) = indexed {
        crate::views::tensor_uses::told(told);
    }
    crate::tensors::settle(rows);
    if let Some((_, notes)) = &repeated {
        notes.iter().for_each(|n| crate::expand::add_note(n));
    }
    crate::views::shared_index::close(rows, held);
    crate::antiderivatives::remember(rows);
    moving.explain();
    // 言葉の行の定義の注（∀ の文は、答えるときにそれまでの注を消すので、行の注として覚える）
    if let Some(w) = &worded {
        w.notes.iter().for_each(|(k, n)| crate::textbook::tell(&rows[*k], n));
    }
    Ok(out)
}

/// [`install`] の、宣言のほか
fn install_opened(src: &str, rows: &mut [String], params: &Params) -> Result<crate::expand::Installed, String> {
    // テンソルの階数・展開・超行列式の行（tensors/ranks/）。値の決まる命令は、数・行列の文に。テンソルの行が書き換わる前に
    let Some(read) = crate::tensor_ranks::rows::open(src, rows, params)? else { return install_tensors(src, rows, params) };
    let out = install_tensors(&read.src, rows, params)?;
    also(Vec::new(), read.uses);
    read.notes.iter().for_each(|(k, n)| crate::textbook::tell(&rows[*k], n));
    Ok(out)
}

/// [`install_opened`] の、階数の行を開いた後
fn install_tensors(src: &str, rows: &mut [String], params: &Params) -> Result<crate::expand::Installed, String> {
    // 構造定数で決めた積 e_ie_j=Σ C^k_{ij} e_k の行（e_i を単位ベクトルと、番号の i を虚数単位と読む前に）
    let tabled = crate::products::open(src, rows, params)?;
    let src = tabled.as_deref().unwrap_or(src);
    // 添字つきのテンソルの行（番号の i を虚数単位と、⊗ を行列の積と読む前に）
    let (tensors, _within) = crate::tensors::open(src, rows, params)?;
    let src = tensors.as_deref().unwrap_or(src);
    // 座標平面の回転 R_{xw}(θ) は、行列の書き方なので先に。単位ベクトル e_i は、外積などの機能が自分の元として読んだ残りを
    // 番号つきの連立の微分方程式 \dot x_i = … と、その端・初めの条件 x_0 = x_n・x(0) = e_1 は、何よりも先に（x_0 = … は数列にも、e_1 は座標の点にも読める）
    let components = crate::views::states::momenta::open(src, rows);
    let src = components.as_deref().unwrap_or(src);
    let odes = crate::views::states::numbered::open(src, rows, params);
    let src = odes.as_deref().unwrap_or(src);
    let sets = crate::numbered::open(src, rows, params);
    let src = sets.as_deref().unwrap_or(src);
    let turned = crate::basis::open(src, rows, params, false)?;
    let src = turned.as_ref().map_or(src, |t| &t.0);
    let opened = open(src, rows, params)?;
    let src = opened.as_deref().unwrap_or(src);
    let based = crate::basis::open(src, rows, params, true)?;
    let src = based.as_ref().map_or(src, |t| &t.0);
    let out = crate::expand::install(crate::expand::Defs::parse(src, params));
    if params.get("n").is_some_and(|n| crate::basis::sized_by_letter(n.re as usize)) {
        crate::expand::note_params(&["n".into()]);
    }
    turned.iter().chain(&based).flat_map(|t| &t.1).for_each(|n| crate::expand::add_note(n));
    // 有限の位相の中の閉包・逆像など（文書 42 の ST6）は、定義の表ができてから値にする
    let (settled, out) = crate::views::finite_topology::settle(src, rows, params, out).map_err(|e| atoms::shown(&e))?;
    let src = settled.as_deref().unwrap_or(src);
    // 代数の演算が台に閉じているか・決めていない含意が 1 通りか（定義の表ができてから調べる）
    let fixed = crate::algebra::verify(rows, params)?;
    if fixed.is_empty() {
        return Ok(out);
    }
    drop(out);
    Ok(crate::expand::install(crate::expand::Defs::parse(&fixed.apply(src, rows), params)))
}

/// 行の左辺の名前（`f(x)=…`・`h=…`・`A=…`）
pub(crate) fn left_name(line: &str) -> Option<String> {
    let scan = Scan::new(line.strip_prefix("@arrow").unwrap_or(line))?;
    let Tok::Var(v) = scan.tok(0)? else { return None };
    let end = if scan.tok(1) == Some(&Tok::LParen) { scan.close(1)? + 1 } else { 1 };
    (scan.tok(end) == Some(&Tok::Rel(Rel::Eq))).then(|| v.clone())
}

/// 数列の定義の行 `a_(n)=…`・`a_(n+1)=…,a_1=1` の名前
fn sequence_name(line: &str) -> Option<String> {
    let (left, _) = line.split_once("_(")?;
    let scan = Scan::new(line).filter(|_| !left.contains(['=', '(']))?;
    let Tok::Var(v) = scan.tok(0)? else { return None };
    let end = (2..scan.len_tokens()).find(|&k| scan.tok(k) == Some(&Tok::RParen) && scan.around(k + 1).is_empty())?;
    (scan.tok(1) == Some(&Tok::Sub) && scan.tok(end + 1) == Some(&Tok::Rel(Rel::Eq))).then(|| v.clone())
}

/// 定義の行の頭 `名前(文字, …)=`・`名前(文字, …)(文字, …)=` の、名前・文字・1 つ目の括弧の文字の数・右辺の始まりの字句
fn head(scan: &Scan) -> Option<(String, Vec<String>, usize, usize)> {
    let Tok::Var(name) = scan.tok(0)? else { return None };
    let mut params: Vec<String> = Vec::new();
    let mut first = 0;
    let mut k = 1;
    for round in 0..2 {
        if scan.tok(k) != Some(&Tok::LParen) {
            break;
        }
        loop {
            let Tok::Var(p) = scan.tok(k + 1)? else { return None };
            if p == name || params.contains(p) {
                return None;
            }
            params.push(p.clone());
            k += 2;
            match scan.tok(k)? {
                Tok::Comma => {}
                Tok::RParen => break,
                _ => return None,
            }
        }
        k += 1;
        if round == 0 {
            first = params.len();
        }
    }
    (first > 0 && scan.tok(k) == Some(&Tok::Rel(Rel::Eq))).then(|| (name.clone(), params, first, k + 1))
}

impl<'a> World<'a> {
    /// 式の一覧を読む。一般の定義が無ければ None
    fn read(lines: &[&str], params: &'a Params) -> Option<World<'a>> {
        // 早い帰り道: 左辺が `…)` で終わる行だけが候補
        let candidate = |l: &str| l.split_once('=').is_some_and(|(h, _)| h.trim_end().ends_with(')') && h.contains('(') && !h.starts_with(['@', '(', '⦃', '[']));
        let mut templates: BTreeMap<String, Template> = BTreeMap::new();
        for l in lines.iter().filter(|l| candidate(l)) {
            let Some(scan) = Scan::new(l) else { continue };
            let Some((name, ps, first, from)) = head(&scan) else { continue };
            if params.contains_key(&name) || templates.contains_key(&name) {
                continue;
            }
            let Some(body) = Scan::new(&scan.from(from)).map(|b| b.with_letters(&ps)) else { continue };
            // 座標・媒介変数と同じ字の w(u,v)=u_1v_2-u_2v_1 も、点の成分を使う行なら（数の関数 w(x)=x² は今までの道）
            // 集合を渡す ρ(A)=∫_A 3x² dx も
            let measured = |p: &String| body.uses(p).any(|k| k > 0 && body.tok(k - 1) == Some(&Tok::Sym('∈')));
            if !crate::expand::definable(&name) && !(crate::expand::callable(&name) && ps.iter().any(|p| body.components(p).is_some() || measured(p))) {
                continue;
            }
            // 測度で決めた集合関数 ν(A) = λ(A)²・P_X(A)²・A⊆[0,1]（文書 41 の CG8）は、文に入れずに、測った大きさから計算する
            if (l.contains("{lambda}") || l.contains("P_(") || l.contains('⊆')) && crate::views::measure::set_function_line(l, lines, params) {
                continue;
            }
            // d がスライダーか仮の引数なら、`d a` は積（W(a,b,c,d)=ad−bc）
            let product = params.contains_key("d") || ps.iter().any(|p| p == "d");
            let slots: Vec<Vec<bool>> = ps.iter().map(|p| KINDS.iter().map(|k| !(product && k.label == kinds::FORM) && (k.used)(&body, p)).collect()).collect();
            templates.insert(name.clone(), Template { name, params: ps, first, body, line: l.to_string(), firm: vec![false; slots.len()], loose: vec![false; slots.len()], slots, needs: false, states: false });
        }
        for l in lines {
            let Some((h, b, _)) = statements::split(l) else { continue };
            let Some(t) = Self::template(l, b, h) else { continue };
            if !templates.contains_key(&t.name) && !params.contains_key(&t.name) && !lines.iter().any(|o| left_name(o).is_some_and(|n| n == t.name)) {
                templates.insert(t.name.clone(), t);
            }
        }
        let mut kept = Vec::new();
        for (r, t) in related::all(lines) {
            if let Some(t) = t {
                templates.insert(r.key.clone(), t);
            }
            kept.push(r);
        }
        spread(&mut templates);
        let all: BTreeSet<String> = templates.keys().cloned().collect();
        let plain: BTreeSet<String> = templates.values().filter(|t| !t.curried() && !t.states).map(|t| t.name.clone()).collect();
        let mut arity = BTreeMap::new();
        let mut tuples = BTreeMap::new();
        for t in templates.values().filter(|t| !t.curried() && !t.states) {
            arity.insert(t.name.clone(), t.params.len());
            if let Some(parts) = t.body.tuple() {
                tuples.insert(t.name.clone(), (t.params.clone(), parts));
            }
        }
        let scaled: Vec<(String, Vec<String>, String)> = templates.values().filter(|t| !t.curried() && !t.states && !tuples.contains_key(&t.name)).map(|t| (t.name.clone(), t.params.clone(), t.body.from(0))).collect();
        let families: Vec<(String, Scan)> = templates.values().filter(|t| !t.states).filter_map(|t| Some((t.name.clone(), Scan::new(&t.body.from(0))?))).collect();
        templates.retain(|_, t| t.states || t.curried() || t.slots.iter().flatten().any(|b| *b));
        if templates.is_empty() && kept.is_empty() && !lines.iter().any(|l| points::maybe(l)) {
            return None;
        }
        let mut world = World {
            params,
            lines: lines.iter().map(|l| l.to_string()).collect(),
            templates,
            functions: plain,
            arity,
            sets: BTreeSet::new(),
            matrices: BTreeSet::new(),
            sequences: lines.iter().filter_map(|l| sequence_name(l)).collect(),
            points: BTreeMap::new(),
            tuples,
            defined: all,
            made: BTreeMap::new(),
            order: Vec::new(),
            called: BTreeSet::new(),
            depth: 0,
            squared: false,
            related: kept,
        };
        // `0=∅` と決めたグラフでは、数字も集合として渡せる（文書 31 の LF7）
        if lines.iter().any(|l| l.split_once('=').is_some_and(|(a, b)| a.trim() == ZERO && b.trim() == "∅")) {
            world.sets.insert(ZERO.into());
        }
        let sequences = world.sequences.clone();
        world.defined.extend(sequences);
        // u(t)=t: 名前だけでは座標・媒介変数の文字も、引数を付けて決めれば関数（文書 33 の残りの組 2）
        for (name, ps, first, _) in lines.iter().filter(|l| candidate(l)).filter_map(|l| head(&Scan::new(l)?)) {
            if !crate::expand::definable(&name) && crate::expand::callable(&name) && !params.contains_key(&name) && ps.len() == first {
                world.arity.insert(name.clone(), ps.len());
                world.functions.insert(name.clone());
                world.defined.insert(name);
            }
        }
        // 引数の無い定義: 名前と、右辺が関数の値のもの（`h=f+g`・`h=f∘g`）・矢印の写像
        let named: Vec<(String, Scan)> = lines
            .iter()
            .filter_map(|l| {
                let (arrow, l) = l.strip_prefix("@arrow").map_or((false, *l), |r| (true, r));
                let (left, right) = l.split_once('=')?;
                let name = crate::expand::set_def_name(left);
                let simple = !name.is_empty() && name.chars().all(|c| c.is_alphanumeric() || c == '_') && !params.contains_key(&name)
                    // u・v・w は、右辺がベクトルのときだけ名前
                    && (crate::expand::definable(&name) || crate::expand::callable(&name) && Scan::new(right).is_some_and(|s| s.tuple().is_some() || s.tok(0) == Some(&Tok::LMat)));
                if !simple {
                    return None;
                }
                world.defined.insert(name.clone());
                if arrow {
                    world.functions.insert(name);
                    return None;
                }
                Some((name, Scan::new(right)?))
            })
            .collect();
        loop {
            let before = world.functions.len();
            for (name, right) in &named {
                if !world.functions.contains(name) && right.uncalled(&world.functions) {
                    world.functions.insert(name.clone());
                }
            }
            if world.functions.len() == before {
                break;
            }
        }
        loop {
            let before = world.matrices.len();
            for (name, right) in &named {
                if world.is_matrix(right, &[]) {
                    world.matrices.insert(name.clone());
                }
            }
            if world.matrices.len() == before {
                break;
            }
        }
        // 集合の名前と族・点の名前。定義が定義を使ってもよいように、増えなくなるまで
        loop {
            let before = world.sets.len() + world.points.len();
            for (name, right) in named.iter().chain(&families) {
                if !world.sets.contains(name) && world.is_set(right, &[]) {
                    world.sets.insert(name.clone());
                }
            }
            for (name, right) in &named {
                if !world.points.contains_key(name) && !world.sets.contains(name) {
                    if let Ok(Some(p)) = world.point(&right.from(0), &[]) {
                        world.points.insert(name.clone(), p.len());
                    }
                }
            }
            if world.sets.len() + world.points.len() == before {
                break;
            }
        }
        // 値が点の式の関数 p(t) = A + tB・p(t) = t𝟏
        for (name, params, body) in scaled {
            if let Ok(Some(parts)) = world.point(&body, &params) {
                world.tuples.insert(name, (params, parts));
            }
        }
        world.functions.retain(|f| !world.sets.contains(f));
        Some(world)
    }

    /// 書き方と名前から、行列と分かる文か: 行列の名前と `⟦…⟧` の積・和・べき・転置・逆行列・小行列（成分・行列式の中は見ない）
    pub(crate) fn is_matrix(&self, s: &Scan, locals: &[String]) -> bool {
        let mut found = false;
        let mut k = 0;
        while k < s.len_tokens() {
            match s.tok(k) {
                Some(Tok::LMat) => {
                    let Some(e) = s.close(k) else { return false };
                    // 1 列だけの ⟦…⟧ はベクトル
                    found |= s.arguments(k, e).len() > 1;
                    k = e;
                }
                Some(Tok::Var(v)) if s.tok(k + 1) != Some(&Tok::Sub) => found |= self.matrices.contains(v) && !locals.contains(v),
                Some(Tok::Var(_)) => {
                    let Some(e) = s.close(k + 2) else { return false };
                    k = e;
                }
                Some(Tok::Op(o)) if matches!(o.as_str(), "transpose" | "inv") => {}
                // 小行列・行列式など: 引数の中の行列は数えない
                Some(Tok::Op(o)) if matches!(o.as_str(), "minor" | "det" | "tr") && s.tok(k + 1) == Some(&Tok::LParen) => {
                    found |= o == "minor";
                    let Some(e) = s.close(k + 1) else { return false };
                    k = e;
                }
                Some(Tok::Num(_) | Tok::Plus | Tok::Minus | Tok::Star | Tok::Slash | Tok::Caret | Tok::LParen | Tok::RParen) => {}
                _ => return false,
            }
            k += 1;
        }
        found
    }

    /// 書き方と名前から、集合と分かる文か
    pub(crate) fn is_set(&self, s: &Scan, locals: &[String]) -> bool {
        let Some(last) = s.len_tokens().checked_sub(1) else { return false };
        let inner = |from: usize| s.close(from) == Some(last) && s.arguments(from, last).first().and_then(|a| Scan::new(a)).is_some_and(|a| self.is_set(&a, locals));
        if s.outside(|t| matches!(t, Tok::Sym('∪' | '∩' | '∖' | '△' | 'ᶜ' | '∁' | '∂'))) {
            return !s.outside(|t| matches!(t, Tok::Rel(_) | Tok::Sym('∈' | '∉' | '∧' | '∨' | '⇒' | '⇔')));
        }
        match s.tok(0) {
            Some(Tok::Sym('⦃')) => s.close(0) == Some(last),
            Some(Tok::Sym('ℝ' | 'ℤ' | 'ℕ' | 'ℂ' | 'ℚ' | '∅')) => last == 0 || s.tok(1) == Some(&Tok::Caret),
            Some(Tok::Var(v)) if self.sets.contains(v) && !locals.contains(v) => {
                last == 0 || s.tok(1) == Some(&Tok::LParen) && s.close(1) == Some(last) || s.tok(1) == Some(&Tok::Caret) && matches!(s.tok(3), Some(Tok::Sym('°')))
            }
            Some(Tok::Num(v)) => last == 0 && v.fract() == 0.0 && *v >= 0.0 && self.sets.contains(ZERO),
            Some(Tok::LParen) => inner(0),
            Some(Tok::Op(o)) if matches!(o.as_str(), "cl" | "interior" | "ext" | "derived") => inner(1),
            Some(Tok::Func(f)) if *f == crate::functions::Func::Conj => inner(1),
            _ => false,
        }
    }

    /// 行の文 1 つを書き換える。定義の行なら、左辺はそのまま、右辺の中では引数の文字を行の中だけの文字と見る
    fn line(&mut self, line: &str, used: &mut Vec<String>) -> Result<String, String> {
        if self.templates.values().any(|t| t.states && t.line == line) {
            return Ok(line.into());
        }
        let Some(scan) = Scan::new(line) else { return Ok(line.into()) };
        // `T(g,x)=3` は、T の定義の行でなく方程式
        let own = |name: &String| self.templates.get(name).is_none_or(|t| t.line == line);
        match head(&scan).filter(|h| own(&h.0)) {
            // 一般の定義の行は、呼び出しごとに具体化するときに読む
            Some((name, ..)) if self.templates.get(&name).is_some_and(Template::sure) => Ok(line.into()),
            Some((_, params, _, from)) => {
                let right = scan.from(from);
                let new = self.text(&right, &params, used)?;
                Ok(if new == right { line.into() } else { format!("{}{new}", scan.until(from)) })
            }
            None => self.text(line, &[], used),
        }
    }

    /// 文の中の、一般の定義の呼び出しを全部具体化する。`locals` は、この文の中だけの文字（一覧の同じ名前を隠す）
    pub(crate) fn text(&mut self, text: &str, locals: &[String], used: &mut Vec<String>) -> Result<String, String> {
        let opened = self.open_builders(text, locals)?;
        let text = opened.as_deref().unwrap_or(text);
        let Some(scan) = Scan::new(text) else { return Ok(text.into()) };
        // ∀p∈ℝ² の p は、この文の中では点の名前（文書 33 の TI11）
        let mut before = Vec::new();
        for (p, n) in self.moving_points(&scan, locals)? {
            before.push((p.clone(), self.points.insert(p, n)));
        }
        let out = self.rewritten(text, &scan, locals, used);
        for (p, old) in before.into_iter().rev() {
            match old {
                Some(n) => self.points.insert(p, n),
                None => self.points.remove(&p),
            };
        }
        out
    }

    fn rewritten(&mut self, text: &str, scan: &Scan, locals: &[String], used: &mut Vec<String>) -> Result<String, String> {
        if let Some(new) = self.relate(scan, locals)? {
            let Some(scan) = Scan::new(&new) else { return Ok(new) };
            return self.rewritten(&new, &scan, locals, used);
        }
        let mut out = String::new();
        let mut done = 0;
        let mut k = 0;
        while let Some(tok) = scan.tok(k) {
            let call = match tok {
                Tok::Var(v) if !locals.contains(v) && self.templates.get(v).is_some_and(|t| t.states) => self.state(scan, k, locals, used)?.map(|(t, end)| (t, end, true)),
                Tok::Var(v) if !locals.contains(v) && scan.tok(k + 1) == Some(&Tok::LParen) => match self.placeholders(scan, k, locals, used)? {
                    Some(f) => Some(f),
                    None if self.templates.contains_key(v) => self.call(scan, k, locals, used)?,
                    None => None,
                },
                _ => None,
            };
            let Some((new, end, whole)) = call else {
                k += 1;
                continue;
            };
            // 行か辺の全部が呼び出し 1 つなら、括弧を付けない（`@int(…)` で始まる行などの、形で見分ける行のまま読むため）
            let states = matches!(tok, Tok::Var(v) if self.templates.get(v).is_some_and(|t| t.states));
            let alone = if states { k == 0 && end + 1 >= scan.len_tokens() } else { (k == 0 || matches!(scan.tok(k - 1), Some(Tok::Rel(_)))) && matches!(scan.tok(end + 1), None | Some(Tok::Eof | Tok::Rel(_))) };
            out.push_str(&scan.chars(done, scan.start(k)));
            // `q((x,y),(1,1))=1` を書き換えた `{…}(x,y)=1` が、定義の行に見えないように
            if !whole && k == 0 && matches!(scan.tok(end + 1), Some(Tok::Rel(Rel::Eq))) {
                out.push_str("1*");
            }
            body::glue(&mut out, &if whole && !alone { format!("({new})") } else { new });
            done = scan.end(end);
            k = end + 1;
        }
        if done == 0 {
            return Ok(text.into());
        }
        body::glue(&mut out, &scan.chars(done, scan.len()));
        Ok(out)
    }

    /// `at` から始まる呼び出しの、書き換えた文・終わりの字句・直に入れた式か。書き換えないなら None（中の引数は、続けて見る）
    fn call(&mut self, scan: &Scan, at: usize, locals: &[String], used: &mut Vec<String>) -> Result<Option<(String, usize, bool)>, String> {
        let Some(Tok::Var(name)) = scan.tok(at) else { return Ok(None) };
        let t = &self.templates[name];
        let (count, first, curried) = (t.params.len(), t.first, t.curried());
        let Some(mut end) = scan.close(at + 1) else { return Ok(None) };
        let mut args = scan.arguments(at + 1, end);
        // 点を 1 つ取る f に成分を並べた f(1,2,3) は、点 (1,2,3)
        if first == 1 && count == 1 && args.len() > 1 && t.slots[0].iter().zip(KINDS).any(|(u, k)| *u && (k.label == kinds::POINT || k.label == kinds::SEQUENCE)) {
            args = vec![format!("({})", args.join(","))];
        }
        if args.len() != first {
            return Ok(None);
        }
        // `D(f)(x)` は 2 つの括弧をまとめて。`D(f)` だけなら、残りの引数の関数
        let mut partial = curried;
        if curried && scan.tok(end + 1) == Some(&Tok::LParen) {
            let Some(last) = scan.close(end + 1) else { return Ok(None) };
            let mut rest = scan.arguments(end + 1, last);
            // 点を 1 つ取る所に成分を並べた `B_1(1,0)` は、点 (1, 0)
            if count - first == 1 && rest.len() >= 2 && t.slots[first].iter().zip(KINDS).any(|(u, k)| *u && k.label == kinds::POINT) {
                rest = vec![format!("({})", rest.join(","))];
            }
            if rest.len() != count - first {
                return Err(format!("{name} の 2 つ目の括弧の引数は {} 個です（{} 個あります）", count - first, rest.len()));
            }
            args.extend(rest);
            end = last;
            partial = false;
        }
        let args: Vec<String> = args.iter().map(|a| self.text(a, locals, used)).collect::<Result<_, _>>()?;
        let mut slots = Vec::new();
        for (j, a) in args.iter().enumerate() {
            slots.push(self.slot(name, j, a, locals)?);
        }
        if !curried && !self.templates[name].ball() && slots.iter().all(|s| matches!(s, Slot::Number(_))) {
            // 数だけの呼び出しは、今までの道（中の引数だけが変わる）
            return Ok(None);
        }
        if partial {
            // 残りの引数の関数: 渡した数は、本体に直に入れる
            for s in slots.iter_mut() {
                if let Slot::Number(a) = s {
                    *s = Slot::Taken(Taken::inline(self, a, locals));
                }
            }
        }
        let (text, whole) = self.instance(name, slots, partial, used)?;
        Ok(Some((text, end, whole)))
    }

    /// 引数 1 つを、使われ方と渡したものから、どの種類で受けるか決める
    fn slot(&mut self, name: &str, j: usize, arg: &str, locals: &[String]) -> Result<Slot, String> {
        if edges::takes_pair(name, j) {
            if let Some(parts) = self.point(arg, locals)?.filter(|p| p.len() != 2) {
                return Err(format!("{} の引数 {} には 2 成分の点を渡してください（{} 成分あります）", shown(name), self.templates[name].params[j], parts.len()));
            }
        }
        // 3 成分の点を使う f に 2 成分の点を渡した（無い成分を飛ばして、違う値にしない）
        if let Some(n) = self.point_size(name, j) {
            if let Some(parts) = self.point(arg, locals)?.filter(|p| p.len() < n) {
                return Err(format!("{} の引数 {} には {n} 成分の点を渡してください（{} は {} 成分です）", shown(name), self.templates[name].params[j], arg.trim(), parts.len()));
            }
        }
        let slots = self.templates[name].slots[j].clone();
        for (kind, _) in KINDS.iter().zip(slots).filter(|(_, used)| *used) {
            if let Some(t) = (kind.take)(self, arg, locals)? {
                return Ok(Slot::Taken(t));
            }
        }
        // 積分する文字だけを入れて使う関数 ∫ g(x)p(x) dx に、数 c を渡した: いつも c の関数（前は c·x と読んで、違う値になっていた）
        let t = &self.templates[name];
        if kinds::integrand(&t.body, &t.params[j], &self.bound(&t.body)) && !arg.trim().is_empty() {
            let numeric = Scan::new(arg).is_some_and(|s| self.local_letters(&s).is_empty() && !s.names().iter().any(|n| locals.contains(n)));
            if numeric {
                return Ok(Slot::Taken(kinds::lambda(self, &["x".into()], arg, locals)?));
            }
        }
        // 関数を受け取る所に、文字 1 つの式を渡した J(x²): x ↦ x² を渡したのと同じ
        let t = &self.templates[name];
        if let Some(letter) = kinds::surely_called(&t.body, &t.params[j]).then(|| self.only_letter(arg, locals)).flatten() {
            crate::expand::add_note(&format!("{}({}) の引数は、関数 {letter} ↦ {} と読みました", shown(name), arg.trim(), arg.trim()));
            return Ok(Slot::Taken(kinds::lambda(self, &[letter], arg, locals)?));
        }
        // 数か関数を、集合にしか読めない所に渡した
        let t = &self.templates[name];
        if let Some((kind, _)) = KINDS.iter().zip(&t.slots[j]).find(|(k, used)| **used && k.strict && (k.sure)(&t.body, &t.params[j])) {
            let what = match Scan::new(arg) {
                Some(s) if s.len_tokens() == 1 => match s.tok(0) {
                    Some(Tok::Num(_)) => Some("数"),
                    Some(Tok::Var(v)) if locals.contains(v) => None,
                    Some(Tok::Var(v)) if self.params.contains_key(v) => Some("数"),
                    Some(Tok::Var(v)) if self.functions.contains(v) => Some("関数"),
                    _ => None,
                },
                _ => None,
            };
            if let Some(what) = what {
                // f(0) の 0 は、f が n 成分の点を取ると分かるときだけ、零ベクトル
                if let Some(zero) = (arg.trim() == ZERO).then(|| self.zero_point(name, j)).flatten() {
                    crate::expand::add_note(&format!("{}(0) の 0 は、零ベクトルと読みました", shown(name)));
                    return self.slot(name, j, &zero, locals);
                }
                return Err(format!("{} の引数 {} には{}を渡してください（{} は{what}です）", shown(name), t.params[j], kind.label, arg.trim()));
            }
        }
        // f(tv) の v が決まっていない（点を受ける所。前は、関数の中の文字 x が無いという誤りになっていた）
        if let Some(n) = self.point_size(name, j) {
            let usual = |v: &str| matches!(v, "t" | "x" | "y" | "z" | "e" | "i" | "theta");
            let free = Scan::new(arg).map(|s| self.local_letters(&s)).unwrap_or_default();
            let free: Vec<String> = free.iter().filter(|v| !locals.contains(v) && !usual(v)).map(|v| crate::expand::pretty_name(v)).collect();
            if !free.is_empty() {
                return Err(format!("{}（{n} 成分のベクトル）を決めてください", free.join("・")));
            }
        }
        Ok(Slot::Number(arg.trim().to_string()))
    }

    /// 具体化した定義を引くか作り、呼び出した所に置く文を返す（直に入れた式なら、2 つ目が真）
    fn instance(&mut self, name: &str, slots: Vec<Slot>, partial: bool, used: &mut Vec<String>) -> Result<(String, bool), String> {
        self.called.insert(name.into());
        if !used.iter().any(|u| u == name) {
            used.push(name.into());
        }
        let mut keys: Vec<&str> = slots.iter().map(|s| if let Slot::Taken(t) = s { t.key.as_str() } else { "" }).collect();
        keys.resize(self.templates[name].params.len(), "");
        let clean: String = name.chars().filter(|c| c.is_alphanumeric()).collect();
        let key = format!("{clean}{MARK}{}{MARK}", keys.join(&MARK.to_string()));
        // 呼び出した所の引数: 数と、渡した文の中の、その場だけの文字
        let mut extra: Vec<String> = Vec::new();
        let mut numbers: Vec<String> = Vec::new();
        for s in &slots {
            match s {
                Slot::Number(a) => numbers.push(a.clone()),
                Slot::Taken(t) => {
                    numbers.extend(t.numbers.iter().cloned());
                    for n in &t.names {
                        if self.defined.contains(n) && !used.contains(n) {
                            used.push(n.clone());
                        }
                    }
                    for l in t.locals.iter().filter(|l| !extra.contains(l)).cloned().collect::<Vec<_>>() {
                        extra.push(l);
                    }
                }
            }
        }
        if partial && !extra.is_empty() {
            return Err(format!("{name} に渡した式の {} は、この場所だけの文字です。残りの引数も書いてください", extra.join(", ")));
        }
        if !self.made.contains_key(&key) {
            self.build(name, &key, &slots, &extra)?;
        }
        let made = &self.made[&key];
        if made.inline {
            let Some(text) = made.text.clone() else { return Err(format!("{name} の定義が自分自身を使っています")) };
            for o in made.origins.clone() {
                if !used.contains(&o) {
                    used.push(o);
                }
            }
            return Ok((text, true));
        }
        numbers.extend(extra);
        Ok(if partial || numbers.is_empty() { (format!("{{{key}}}"), false) } else { (format!("{{{key}}}({})", numbers.join(",")), false) })
    }

    fn build(&mut self, name: &str, key: &str, slots: &[Slot], extra: &[String]) -> Result<(), String> {
        if self.made.len() >= LIMIT || self.depth >= DEPTH {
            return Err(format!("{name} の定義が、渡すものを変えながら自分を呼び続けています"));
        }
        let t = &self.templates[name];
        let mut taken: Vec<Option<&Taken>> = slots.iter().map(|s| if let Slot::Taken(t) = s { Some(t) } else { None }).collect();
        taken.resize(t.params.len(), None);
        // 引数（2 つ目の括弧だけが残る形 `D(f)` でも、残りの引数はそのまま引数）
        let filled = body::fill(&t.body, &t.params, &taken, extra, &|n| self.params.contains_key(n) || self.defined.contains(n));
        let set = Scan::new(&filled.text).is_some_and(|s| self.is_set(&s, &filled.params));
        let inline = filled.params.is_empty() && !set;
        self.made.insert(key.into(), Made { text: None, inline, origins: vec![name.into()] });
        self.order.push(key.into());
        self.defined.insert(key.into());
        if set {
            self.sets.insert(key.into());
        } else if !filled.params.is_empty() {
            self.functions.insert(key.into());
            self.arity.insert(key.into(), filled.params.len());
        }
        let mut used = vec![name.to_string()];
        self.depth += 1;
        let text = self.text(&filled.text, &filled.params, &mut used);
        self.depth -= 1;
        let text = text?;
        if let Some(parts) = Scan::new(&text).and_then(|s| s.tuple()) {
            self.tuples.insert(key.into(), (filled.params.clone(), parts));
        }
        let line = match (inline, filled.params.is_empty()) {
            (true, _) => text,
            (false, true) => format!("{{{key}}}={text}"),
            (false, false) => format!("{{{key}}}({})={text}", filled.params.join(",")),
        };
        *self.made.get_mut(key).expect("今入れた") = Made { text: Some(line), inline, origins: used };
        Ok(())
    }

    /// 隠れた定義 `名前(引数)=右辺`（`params` が `_(n)` なら数列）を足して、その名前を返す（名前の無い関数・組み込みの関数）
    pub(crate) fn hide(&mut self, key: String, params: &str, right: &str, function: bool) -> String {
        if !self.made.contains_key(&key) {
            let line = match params {
                "" => format!("{{{key}}}={right}"),
                p if p.starts_with('_') => format!("{{{key}}}{p}={right}"),
                p => format!("{{{key}}}({p})={right}"),
            };
            self.made.insert(key.clone(), Made { text: Some(line), inline: false, origins: Vec::new() });
            self.order.push(key.clone());
            self.defined.insert(key.clone());
            if params.starts_with('_') {
                self.sequences.insert(key.clone());
            } else if function {
                self.functions.insert(key.clone());
                if !params.is_empty() {
                    self.arity.insert(key.clone(), params.split(',').count());
                }
            } else {
                self.sets.insert(key.clone());
            }
        }
        format!("{{{key}}}")
    }

    /// 隠れた点の定義 `名前=(…)`（成分 `n` 個）
    pub(crate) fn hide_point(&mut self, key: String, right: &str, n: usize) -> String {
        let name = self.hide(key.clone(), "", right, false);
        self.sets.remove(&key);
        self.points.insert(key, n);
        name
    }

    /// 隠れた行列の定義 `名前=⟦…⟧`
    pub(crate) fn hide_matrix(&mut self, key: String, right: &str) -> String {
        let name = self.hide(key.clone(), "", right, false);
        self.sets.remove(&key);
        self.matrices.insert(key);
        name
    }

    /// 文が自分で束縛している文字
    pub(crate) fn bound(&self, scan: &Scan) -> BTreeSet<String> {
        scan.bound(&|n| self.params.contains_key(n) || self.defined.contains(n))
    }

    /// 数の式の、決まっていない文字がただ 1 つで、関数の変数によく使う文字なら、その文字
    fn only_letter(&self, arg: &str, locals: &[String]) -> Option<String> {
        let s = Scan::new(arg)?;
        let numeric = !s.outside(|t| matches!(t, Tok::Sym(_) | Tok::LMat | Tok::Rel(_) | Tok::Compose | Tok::Prime | Tok::Comma));
        let free = self.local_letters(&s);
        let [v] = free.as_slice() else { return None };
        (numeric && matches!(v.as_str(), "x" | "t" | "s" | "u" | "y" | "theta") && !locals.contains(v) && !s.names().iter().any(|n| locals.contains(n))).then(|| v.clone())
    }

    /// 文の中の文字のうち、スライダーでも定義でもないもの（呼び出した所だけの文字と、座標）
    pub(crate) fn local_letters(&self, scan: &Scan) -> Vec<String> {
        let bound = self.bound(scan);
        scan.names().into_iter().filter(|n| !bound.contains(n) && !self.params.contains_key(n) && !self.defined.contains(n)).collect()
    }

    /// 一般の定義と分かる行の説明
    fn infos(&self) -> BTreeMap<String, Info> {
        let mut out = BTreeMap::new();
        for t in self.templates.values() {
            if t.sure() || self.called.contains(&t.name) {
                // いくつもの種類に読める引数は、使われ方で決まる種類を先に言う
                let kind = |j: usize| {
                    let used = || KINDS.iter().zip(&t.slots[j]).filter(|(_, b)| **b).map(|(k, _)| k);
                    let sure = used().find(|k| (k.sure)(&t.body, &t.params[j]));
                    // 文の中の `|x-a|` の a は、数でも点でもよい
                    // ∧ の隣は「かつ」のことが多いので、使われ方だけでは「形式」と言わない
                    sure.or_else(|| used().find(|k| k.label != kinds::FORM && !((t.loose[j] || t.states) && k.label == kinds::POINT)))
                };
                let params = t.params.iter().enumerate().map(|(j, p)| (p.clone(), kind(j))).collect();
                out.insert(t.line.clone(), Info { name: t.name.clone(), params, first: t.first, states: t.states, text: None, edge: None });
            }
        }
        out
    }
}

/// 引数をそのまま、ほかの一般の定義の引数に渡していれば、その種類で使っている（`V(f,x)=T(f,x)+T(f,2x)`）。
/// 使われ方だけで数でないと分かる引数も、ここで決める
fn spread(templates: &mut BTreeMap<String, Template>) {
    // (定義, 引数の番号, 渡した先, その引数の番号)
    let mut passes: Vec<(String, usize, String, usize)> = Vec::new();
    let mut points: Vec<(String, usize, bool)> = Vec::new();
    let mut needs: Vec<String> = Vec::new();
    for t in templates.values() {
        for k in 0..t.body.len_tokens() {
            let Some(Tok::Var(g)) = t.body.tok(k) else { continue };
            // 引数の関数に渡す式の文字 `d(p,c)`・`f(p+hv)` は、点かもしれない（渡されたものが点のときだけ、点として受ける）
            if t.params.contains(g) && t.body.tok(k + 1) == Some(&Tok::LParen) {
                let Some(end) = t.body.close(k + 1) else { continue };
                // ⦃p∣d(p,c)<r⦄ の p と並ぶ c は、p と同じく点
                let beside = t.body.arguments(k + 1, end).iter().any(|a| a.trim() != "x" && t.body.gathered(a.trim()));
                points.extend(t.params.iter().enumerate().filter(|(_, p)| t.body.uses(p).any(|j| k < j && j < end)).map(|(i, _)| (t.name.clone(), i, beside)));
                continue;
            }
            if !templates.contains_key(g) || t.body.tok(k + 1) != Some(&Tok::LParen) {
                continue;
            }
            let Some(end) = t.body.close(k + 1) else { continue };
            for (j, a) in t.body.arguments(k + 1, end).iter().enumerate() {
                if let Some(i) = t.params.iter().position(|p| *p == a.trim().trim_matches(['{', '}'])) {
                    passes.push((t.name.clone(), i, g.clone(), j));
                    continue;
                }
                // 点を受ける所に渡した式の文字 `N(a-b)` の a・b も、点かもしれない（番号で成分を使う f(x)=max_i x_i も）
                let counted = || templates[g].slots.get(j).is_some_and(|s| s.iter().zip(KINDS).any(|(u, k)| *u && k.label == kinds::SEQUENCE));
                if points::takes_point(&templates[g], j) || counted() {
                    let Some(s) = Scan::new(a) else { continue };
                    // 組を書いた f((1,1,1)+t(0,0,1)) の t は数
                    if counted() && !(0..s.len_tokens()).any(|k| s.tok(k) == Some(&Tok::Comma)) && !s.names().is_empty() && s.names().iter().all(|n| t.params.contains(n)) {
                        needs.push(t.name.clone());
                    }
                    let plain = |k: usize| s.around(k).iter().all(|&o| o == 0 || matches!(s.tok(o - 1), Some(Tok::Plus | Tok::Minus | Tok::Star | Tok::Num(_))));
                    points.extend(t.params.iter().enumerate().filter(|(_, p)| s.uses(p).any(plain)).map(|(i, _)| (t.name.clone(), i, false)));
                }
            }
        }
    }
    let at = KINDS.iter().position(|k| k.label == kinds::POINT).expect("表にある");
    for n in needs {
        templates.get_mut(&n).expect("集めた名前").needs = true;
    }
    let mut close: BTreeSet<(String, usize)> = BTreeSet::new();
    for (name, i, beside) in points {
        let t = templates.get_mut(&name).expect("集めた名前");
        t.loose[i] |= !t.slots[i][at];
        t.slots[i][at] = true;
        if beside {
            close.insert((name, i));
        }
    }
    for (name, i) in close {
        templates.get_mut(&name).expect("集めた名前").loose[i] = false;
    }
    loop {
        let mut changed = false;
        for (from, i, to, j) in &passes {
            let Some(s) = templates[to].slots.get(*j).cloned() else { continue };
            let mine = &mut templates.get_mut(from).expect("集めた名前").slots[*i];
            for (m, b) in mine.iter_mut().zip(s) {
                changed |= b && !*m;
                *m |= b;
            }
        }
        if !changed {
            break;
        }
    }
    for t in templates.values_mut() {
        t.firm = t.params.iter().zip(&t.slots).map(|(p, s)| KINDS.iter().zip(s).any(|(k, b)| *b && (k.sure)(&t.body, p))).collect();
    }
    loop {
        let more: Vec<(String, usize)> = passes.iter().filter(|(from, i, to, j)| templates[to].firm.get(*j) == Some(&true) && !templates[from].firm[*i]).map(|p| (p.0.clone(), p.1)).collect();
        if more.is_empty() {
            return;
        }
        for (n, i) in more {
            templates.get_mut(&n).expect("集めた名前").firm[i] = true;
        }
    }
}
