//! テンソルネットワークの行の読み: $\sum_{j,k}A_{ij}B_{jk}C_{kl}$・行列の積 $ABC$・$\operatorname{tr}(ABC)$ を、テンソルと番号の図（頂点と辺）にする。
//! 数え方・最小の順・値の計算は [`fieldnum::networks`]、文と絵は `views/networks.rs`。
//!
//! | 行 | すること |
//! |---|---|
//! | `{network}(式)` | 図と、縮約の順の費用 |
//! | `{contractionorder}(A,B,C)`・`{contractionorder}(式)` | 同じ図に、順ごとの費用の表を足す |
//! | 3 つ以上のテンソルの式だけの行で、今までの道が答えるもの | 今までの答えのまま、行の下に図へ進むボタン |
//! | 3 つ以上のテンソルの式だけの行で、成分の決まっていないもの（Σ の式・形だけ宣言した行列の積） | `{network}(式)` と同じ図 |
//! | `A∈ℝ^(50×3)`（A を決めた行が無い） | 形だけの宣言 |
//!
//! - 入口は [`open`]（`generic::install` の頭）。`{network}`・`Σ`・行列の名前の並びのどれでもない行は、字の並びだけ見てすぐ帰る。自分で答える行は `@tensornet(番号)` に替える
//! - 番号は、その行の Σ の下に書いたものだけを足す。`{network}` の中で Σ を 1 つも書かなければ、2 度出る番号を足す（縮約の約束）
//! - $\delta_{abc}$ は、番号 a, b, c を 1 つの共有の点にまとめたもの（$\sum_jA_{ij}B_{jk}C_{jl}$ の j と同じ図）
//! - 番号の i は虚数単位にしない。読めない形（$B_{j+1,k}$・平方根などのべき）は、図にせずに理由を言う

use std::cell::RefCell;

use dashu::base::BitTest;
use fieldnum::networks::{self as core, Count, Net, Plan, Ring, Tree};

use crate::eval::Params;
use crate::exact::matrix::{self, EMat};
use crate::exact::num::{self, Nat};
use crate::exact::term::{self, Term};
use crate::expand::linalg::Mat;
use crate::generic::Scan;
use crate::parser::{Constant, Expr, Tok};
use crate::views::{split_args, split_outside, written};

/// 図へ進む行・順ごとの費用の命令の名前
pub(crate) const NETWORK: &str = "network";
pub(crate) const ORDER: &str = "contractionorder";
/// 読んだ行の印
const MARK: &str = "@tensornet(";
/// 値を出す掛け算の数の上限（定義の和をそのまま計算する仕事。時間の守り）
const WORTH: u128 = 60_000;
/// 全部の順の値を比べる、掛け算の数の合計の上限（時間の守り）
const COMPARED: u128 = 60_000;

/// テンソルの軸
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Axis {
    Letter(usize),
    /// 数で書いた番号 $A_{1j}$
    Fixed(usize),
}

/// テンソル 1 つ
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Tensor {
    /// 定義の名前（`A`・`G1`・`vec_A`）
    pub name: String,
    /// 上に書いた番号 $A^{(1)}$
    pub label: String,
    /// 行列の積の中で、転置して使うか（番号を付けた式では、番号の順が表すので偽）
    pub turned: bool,
    /// 逆行列を使うか
    pub inverse: bool,
    /// 成分を共役にするか（$A^*$ は、転置と共役の両方）
    pub conj: bool,
    pub axes: Vec<Axis>,
}

/// 番号 1 つ
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Letter {
    pub name: String,
    /// 足す番号か（違えば、外に出る番号）
    pub summed: bool,
    /// Σ に書いた範囲
    pub range: Option<(String, String)>,
}

/// 式の読み
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Reading {
    pub tensors: Vec<Tensor>,
    pub letters: Vec<Letter>,
    /// 外に出る番号（答えの軸の順）
    pub open: Vec<usize>,
    /// 式の括弧が決めている順
    pub written: Option<Tree>,
    /// 前に掛けた数
    pub coefficients: Vec<String>,
    /// 行列の積の書き方か（番号の字は、こちらで付けたもの）
    pub matrix: bool,
    /// Σ を書かずに、2 度出る番号を足したか
    pub implied: bool,
    /// $\delta$ で 1 つにした番号の字
    pub merged: Vec<Vec<String>>,
}

/// 行の種類
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum What {
    /// `{network}(…)`
    Picture,
    /// `{contractionorder}(…)`
    Orders,
    /// 式だけの行（成分が決まっていない）
    Alone,
    /// 式だけの行（今までの答えのまま、ボタンだけ）
    Button,
    /// 形だけの宣言
    Declared,
}

/// 読んだ行
#[derive(Debug, Clone)]
pub(crate) struct Shown {
    pub what: What,
    pub reading: Reading,
    /// テンソルごとの、宣言した形（数か、決まっていない文字の文）
    declared: Vec<Option<Vec<String>>>,
    /// 宣言の行なら、名前と形
    pub declares: Vec<(String, Vec<String>)>,
    /// 使った定義とスライダー（定義の行をたどったもの）
    pub uses: Vec<String>,
    /// テンソルごとの、並べ替えの符号 $\varepsilon_{ijk}$ か
    signs: Vec<bool>,
}

thread_local! {
    static SHOWN: RefCell<Vec<(String, Shown)>> = const { RefCell::new(Vec::new()) };
}

/// 覚えておく行の数。1 つの行を読む間に、ほかの機能が式の一覧をもう一度開くことがあるので、そのたびには消さない
const KEPT: usize = 64;

fn keep(key: String, s: Shown) {
    SHOWN.with(|x| {
        let mut x = x.borrow_mut();
        x.retain(|o| o.0 != key);
        x.push((key, s));
        let more = x.len().saturating_sub(KEPT);
        x.drain(..more);
    });
}

pub(crate) fn shown(source: &str) -> Option<Shown> {
    SHOWN.with(|s| s.borrow().iter().find(|x| x.0 == source.trim()).map(|x| x.1.clone()))
}

fn remember(line: &str, s: Shown) -> String {
    let text = format!("{line}{s:?}");
    let n = text.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3));
    let key = format!("{MARK}{})", n % 1_000_000_007);
    keep(key.clone(), s);
    key
}

/// 字の並びだけの、早い見分け
fn maybe(line: &str) -> bool {
    line.contains("{network}")
        || line.contains("{contractionorder}")
        || line.contains("@sum") && line.contains("_(")
        || line.contains("{einsum}")
        || line.contains("∈ℝ^(") || line.contains("∈ℂ^(") || line.contains("∈M_(") || line.contains("{Mat}")
        || bare_product(line)
}

/// 大文字の名前だけの並びかもしれない行 `ABC`・`(AB)C`・`@tr(ABC)`・`D=ABC`
fn bare_product(line: &str) -> bool {
    let body = right_side(line);
    let body = body.strip_prefix("@tr").unwrap_or(body);
    body.chars().filter(char::is_ascii_uppercase).count() >= 3 && body.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || " ()^_*{}vec∗†".contains(c))
}

/// 名前だけの左辺 `D=`・`D_(il)=` の右の式（左辺が無ければ全部）
fn right_side(line: &str) -> &str {
    let Some((left, right)) = line.split_once('=') else { return line };
    let simple = left.trim().chars().all(|c| c.is_alphanumeric() || " _{}(),".contains(c));
    if simple && !left.is_empty() && !right.contains(['=', '⇔', '⇒']) { right } else { line }
}

/// 今までの答えのままボタンを足す行（番号）と、その読み
pub(crate) type Offer = Option<(usize, Shown)>;

/// 式の一覧 `src` を見ながら、これから読む行を読む
pub(crate) fn open(src: &str, rows: &mut [String], params: &Params) -> Result<Offer, String> {
    let mut offer = None;
    for (at, r) in rows.iter_mut().enumerate() {
        if !maybe(r) {
            continue;
        }
        let lines: Vec<&str> = src.lines().map(str::trim).collect();
        let page = Page { lines: &lines, params };
        let line = r.trim().to_string();
        if let Some(s) = page.command(&line)? {
            *r = remember(&line, s);
        } else if let Some(s) = page.declaration(&line) {
            *r = remember(&line, s);
        } else if let Some(s) = page.formula(&line) {
            if s.what == What::Button {
                offer = Some((at, s));
            } else {
                *r = remember(&line, s);
            }
        }
    }
    Ok(offer)
}

/// 全部の書き直しの後: ボタンを足す行の、今の文を覚える（前に読んだときのボタンは消す）
pub(crate) fn settle(offer: Offer, rows: &[String]) {
    SHOWN.with(|x| x.borrow_mut().retain(|o| o.1.what != What::Button || !rows.iter().any(|r| r.trim() == o.0)));
    if let Some((r, s)) = offer.and_then(|(at, s)| Some((rows.get(at)?, s))) {
        keep(r.trim().to_string(), s);
    }
}

/// 式の一覧
struct Page<'a> {
    lines: &'a [&'a str],
    params: &'a Params,
}

/// 大きさを書いた形 `50×3`・`2×3×4`・`3`
fn shape_text(space: &str) -> Option<Vec<String>> {
    let space = space.trim();
    let named = space.strip_prefix("{Mat}").map(str::trim_start);
    if let Some(rest) = space.strip_prefix("M_(").or_else(|| named?.strip_prefix("_(").or_else(|| named?.strip_prefix('('))) {
        // M_{2,3}(ℝ)・M_{2×3}(ℝ)・M_n(ℝ)・Mat(2,3;ℝ)
        let (inner, field) = rest.split_once(')')?;
        let (inner, field) = inner.split_once(';').map_or((inner, field.trim().trim_start_matches('(').trim_end_matches(')')), |(a, b)| (a, b));
        if !matches!(field.trim(), "ℝ" | "ℂ" | "ℚ" | "ℤ") {
            return None;
        }
        let sizes: Vec<String> = inner.split([',', '×']).map(|t| t.trim().to_string()).collect();
        return match sizes.as_slice() {
            [n] => Some(vec![n.clone(), n.clone()]),
            [_, _] => Some(sizes),
            _ => None,
        };
    }
    let inner = space.strip_prefix(['ℝ', 'ℂ', 'ℚ', 'ℤ'])?.trim().strip_prefix("^(")?.strip_suffix(')')?;
    let sizes: Vec<String> = split_outside(inner, '×')?.into_iter().map(|a| a.text).collect();
    (!sizes.is_empty() && sizes.iter().all(|s| !s.is_empty())).then_some(sizes)
}

/// 宣言の行 `A∈ℝ^(50×3),B∈ℝ^(3×80)`・`A,B∈ℝ^(2×2)` の、名前と形
fn declarations(line: &str) -> Option<Vec<(String, Vec<String>)>> {
    if !line.contains('∈') || line.contains(['=', '<', '>', '∣', '@', '∀', '∃', '⦃']) {
        return None;
    }
    let mut out: Vec<(String, Vec<String>)> = Vec::new();
    let mut waiting: Vec<String> = Vec::new();
    for piece in split_args(line)? {
        let (name, space) = match piece.text.split_once('∈') {
            Some((n, s)) => (n, Some(s)),
            None => (piece.text.as_str(), None),
        };
        // T_{ijk} ∈ ℝ^{2×3×4} は T
        let name = name.trim().split("_(").next()?;
        let plain = |c: char| c.is_ascii_alphanumeric() || c == '_';
        let inner = name.trim_start_matches('{').replacen('}', "", 1);
        if name.is_empty() || !name.starts_with(|c: char| c.is_ascii_alphabetic() || c == '{') || !inner.chars().all(plain) {
            return None;
        }
        waiting.push(crate::views::unwritten(name));
        if let Some(space) = space {
            let shape = shape_text(space)?;
            out.extend(waiting.drain(..).map(|n| (n, shape.clone())));
        }
    }
    (waiting.is_empty() && !out.is_empty()).then_some(out)
}

impl Page<'_> {
    /// 名前を決めている行（成分の式 `A_(ij)=…` も）の右辺
    fn definition(&self, name: &str) -> Option<&str> {
        let text = written(name);
        self.lines.iter().find_map(|l| {
            let rest = l.strip_prefix(&text)?;
            let rest = match rest.strip_prefix("_(") {
                Some(r) => r.split_once(')')?.1,
                None => rest,
            };
            rest.trim_start().strip_prefix('=').filter(|r| !r.starts_with('='))
        })
    }

    fn declared(&self, name: &str) -> Option<Vec<String>> {
        self.lines.iter().filter(|l| l.contains('∈')).find_map(|l| declarations(l)?.into_iter().find(|d| d.0 == name).map(|d| d.1))
    }

    /// 決めた行の無い $\varepsilon_{ijk}$（並べ替えの符号）か
    fn is_sign(&self, t: &Tensor) -> bool {
        matches!(t.name.as_str(), "varepsilon" | "epsilon") && t.label.is_empty() && t.axes.len() >= 2 && !self.known(&t.name) && !self.params.contains_key(&t.name)
    }

    fn known(&self, name: &str) -> bool {
        self.definition(name).is_some() || self.declared(name).is_some()
    }

    /// 行列の積の中の名前の、軸の数（1 はベクトル、2 は行列）。決めた行が無ければ、小文字をベクトルと読む
    fn axes_of(&self, name: &str) -> Result<usize, String> {
        if let Some(d) = self.declared(name).filter(|_| self.definition(name).is_none()) {
            return if d.len() <= 2 { Ok(d.len()) } else { Err(format!("{} は軸が {} 本なので、行列の積の並びには書けません。Σ と番号で書いてください", shown_name(name), d.len())) };
        }
        if let Some(d) = self.definition(name).map(str::trim_start) {
            if let Some(m) = d.strip_prefix('⟦') {
                return Ok(if m.split(';').next().is_some_and(|r| r.contains(',')) || !m.contains(';') { 2 } else { 1 });
            }
            if d.starts_with('(') && split_args(d.trim_end().strip_prefix('(').and_then(|d| d.strip_suffix(')')).unwrap_or("")).is_some_and(|a| a.len() > 1) {
                return Ok(1);
            }
        }
        let base = name.strip_prefix("vec_").unwrap_or(name);
        Ok(if base.starts_with(|c: char| c.is_ascii_uppercase()) { 2 } else { 1 })
    }

    fn shown(&self, what: What, reading: Reading) -> Shown {
        let declared = reading.tensors.iter().map(|t| self.declared(&t.name).filter(|_| t.label.is_empty() && self.definition(&t.name).is_none())).collect();
        let mut uses: Vec<String> = reading.tensors.iter().filter(|t| t.label.is_empty()).map(|t| t.name.clone()).collect();
        uses.extend(reading.letters.iter().flat_map(|l| &l.range).flat_map(|(a, b)| names_in(a).into_iter().chain(names_in(b))));
        uses.extend(reading.coefficients.iter().flat_map(|c| names_in(c)));
        let uses = self.reached(uses);
        let signs = reading.tensors.iter().map(|t| self.is_sign(t)).collect();
        Shown { what, reading, declared, declares: Vec::new(), uses, signs }
    }

    /// 名前から、定義・宣言の行をたどって行き着く、定義とスライダーの名前
    fn reached(&self, from: Vec<String>) -> Vec<String> {
        let (mut out, mut waiting) = (Vec::new(), from);
        while let Some(n) = waiting.pop() {
            if out.contains(&n) || !self.params.contains_key(&n) && !self.known(&n) {
                continue;
            }
            let text = written(&n);
            waiting.extend(self.lines.iter().filter(|l| l.starts_with(&text)).flat_map(|l| names_in(l)));
            waiting.extend(self.declared(&n).into_iter().flatten().flat_map(|t| names_in(&t)));
            out.push(n);
        }
        out
    }

    /// `{network}(式)`・`{contractionorder}(A,B,C)` だけの行
    fn command(&self, line: &str) -> Result<Option<Shown>, String> {
        let Some(head) = crate::views::head(line).filter(|h| h.name == NETWORK || h.name == ORDER) else { return Ok(None) };
        // 利用者が同じ名前を決めていれば、そちら
        if self.params.contains_key(&head.name) || self.lines.iter().any(|l| crate::generic::left_name(l).is_some_and(|n| n == head.name)) {
            return Ok(None);
        }
        let Some(args) = head.args else { return Err(format!("{} は、行にそれだけを書いてください", head.name)) };
        if args.iter().any(|a| a.text.is_empty()) || args.is_empty() {
            return Err(format!("{}(…) の中に、Σ の式 $\\sum_{{j,k}}A_{{ij}}B_{{jk}}C_{{kl}}$ か、行列の積 $ABC$ を書いてください", head.name));
        }
        if let Some((rule, list)) = labelled(line) {
            let reading = self.einsum(&rule, &list)?;
            return Ok(Some(self.shown(if head.name == NETWORK { What::Picture } else { What::Orders }, reading)));
        }
        // 並べた行列は、左からの積
        let text = if args.len() == 1 { args[0].text.clone() } else { args.iter().map(|a| format!("({})", a.text)).collect::<Vec<_>>().join("*") };
        // 答えに名前を付けた式 D_{il}=Σ… は、右辺の図（答えの軸は、左辺の番号の順）
        let body = right_side(&text);
        let mut reading = self.read(body, true)?;
        if body.len() < text.len() && !reading.matrix {
            let left = &text[..text.len() - body.len()];
            if let Some(names) = left.split_once("_(").and_then(|(_, t)| letters_of(t.split_once(')')?.0)) {
                reading.arrange(&names)?;
            }
        }
        // A, B, C と並べただけなら、括弧の順は決まっていない
        if args.len() > 2 {
            reading.written = None;
        }
        Ok(Some(self.shown(if head.name == NETWORK { What::Picture } else { What::Orders }, reading)))
    }

    /// 形だけの宣言（行列かテンソル）
    fn declaration(&self, line: &str) -> Option<Shown> {
        let list = declarations(line)?;
        let own = |n: &str| self.definition(n).is_none() && !self.params.contains_key(n);
        if !list.iter().any(|(_, s)| s.len() >= 2) || !list.iter().all(|(n, _)| own(n)) {
            return None;
        }
        let uses = self.reached(list.iter().flat_map(|d| &d.1).flat_map(|t| names_in(t)).collect());
        Some(Shown { what: What::Declared, reading: Reading::default(), declared: Vec::new(), declares: list, uses, signs: Vec::new() })
    }

    /// 式だけの行・名前を決める行の右辺
    fn formula(&self, line: &str) -> Option<Shown> {
        let body = right_side(line);
        let reading = match body.contains("{einsum}").then(|| labelled(body)) {
            // 答えの軸の順が式に出てくる順と違うものは、Σ の式に書き直せない
            Some(e) => e.and_then(|(rule, list)| self.einsum(&rule, &list).ok()).filter(|r| r.open.is_sorted())?,
            None => self.read(body, false).ok()?,
        };
        // 順を選べるのは 3 つから
        if reading.tensors.len() < 3 {
            return None;
        }
        let defined = |t: &Tensor| t.label.is_empty() && (self.definition(&t.name).is_some() || self.is_sign(t));
        let all = reading.tensors.iter().all(defined);
        if reading.matrix {
            // 行列の名前だと分かるものだけ
            if !reading.tensors.iter().all(|t| self.known(&t.name)) {
                return None;
            }
            return Some(self.shown(if all { What::Button } else { What::Alone }, reading)).filter(|s| s.what == What::Button || body == line);
        }
        if !reading.tensors.iter().any(|t| t.axes.len() > 1) {
            return all.then(|| self.shown(What::Button, reading));
        }
        if all {
            return Some(self.shown(What::Button, reading));
        }
        // 成分の決まっていない式。決めた行がいくつかだけあるときは、足りない行を今までの誤りが言う
        let none = !reading.tensors.iter().any(|t| self.definition(&t.name).is_some());
        (body == line && none).then(|| self.shown(What::Alone, reading))
    }

    fn read(&self, text: &str, command: bool) -> Result<Reading, String> {
        let text = plain_i(text);
        let s = Scan::new(&text).ok_or("テンソルの式を読めません")?;
        let mut r = Reader { page: self, s: &s, command, out: Reading::default(), scopes: Vec::new(), free: Vec::new(), sums: false };
        let part = r.product(0, s.len_tokens())?;
        r.finish(part)
    }
}

impl Page<'_> {
    /// `einsum("ij,jk->ik",A,B)` の書き方: 右に無い番号について足す。-> の無い形は、1 回だけ出る番号をアルファベットの順に残す
    fn einsum(&self, rule: &str, list: &[String]) -> Result<Reading, String> {
        let (left, right) = rule.split_once("->").map_or((rule, None), |(a, b)| (a, Some(b)));
        let groups: Vec<Vec<char>> = left.split(',').map(|g| g.chars().collect()).collect();
        if groups.len() != list.len() {
            return Err(format!("番号の組は {} つ、テンソルは {} つです", groups.len(), list.len()));
        }
        if let Some(g) = groups.iter().find(|g| g.is_empty() || g.iter().any(|c| !c.is_ascii_alphabetic())) {
            return Err(format!("番号の組「{}」は、英字だけで書いてください", g.iter().collect::<String>()));
        }
        let mut letters: Vec<char> = Vec::new();
        groups.iter().flatten().for_each(|c| if !letters.contains(c) { letters.push(*c) });
        let out: Vec<char> = match right {
            Some(r) => r.chars().collect(),
            None => {
                let mut once: Vec<char> = letters.iter().copied().filter(|c| groups.iter().flatten().filter(|x| *x == c).count() == 1).collect();
                once.sort_unstable();
                once
            }
        };
        if out.iter().enumerate().any(|(k, c)| !letters.contains(c) || out[..k].contains(c)) {
            return Err("-> の右には、左にある番号だけを 1 回ずつ書いてください".into());
        }
        let commas = |g: &[char]| g.iter().map(ToString::to_string).collect::<Vec<_>>().join(",");
        let summed: Vec<char> = letters.iter().copied().filter(|c| !out.contains(c)).collect();
        let mut text = if summed.is_empty() { String::new() } else { format!("@sumset(({}); ⊤)", commas(&summed)) };
        for (g, t) in groups.iter().zip(list) {
            let name = matches!(Scan::new(t), Some(s) if s.len_tokens() == 1 && matches!(s.tok(0), Some(Tok::Var(_))));
            text += &if name { format!(" {t}_({})", commas(g)) } else { format!(" @falling({t},{})", commas(g)) };
        }
        let mut r = self.read(&text, true)?;
        r.implied = false;
        r.letters.iter_mut().for_each(|l| l.summed &= !out.iter().any(|c| l.name == c.to_string()));
        r.open = (0..r.letters.len()).filter(|k| !r.letters[*k].summed).collect();
        r.arrange(&out.iter().map(ToString::to_string).collect::<Vec<_>>())?;
        Ok(r)
    }
}

impl Reading {
    /// 答えの軸を、書いた番号の順に並べる
    fn arrange(&mut self, names: &[String]) -> Result<(), String> {
        let find = |n: &String| self.open.iter().copied().find(|k| self.letters[*k].name == *n);
        let found: Option<Vec<usize>> = names.iter().map(find).collect();
        match found {
            Some(o) if o.len() == self.open.len() && (1..o.len()).all(|k| !o[..k].contains(&o[k])) => self.open = o,
            _ => {
                let list = |v: Vec<String>| if v.is_empty() { "なし".to_string() } else { v.join(", ") };
                let (left, right) = (list(names.iter().map(|n| shown_name(n)).collect()), list(self.open.iter().map(|k| shown_name(&self.letters[*k].name)).collect()));
                return Err(format!("答えに書いた番号（{left}）と、外に出る番号（{right}）が違います"));
            }
        }
        Ok(())
    }
}

/// `命令("ij,jk->ik",A,B)`・`{network}({einsum}(…))` の、番号の付け方とテンソルの文。この書き方でなければ None
fn labelled(line: &str) -> Option<(String, Vec<String>)> {
    let line = line.trim();
    let inner = line[line.find('(')? + 1..].strip_suffix(')')?.trim();
    if inner.starts_with("{einsum}") {
        return labelled(inner);
    }
    let (rule, rest) = match inner.strip_prefix('"') {
        Some(t) => t.split_once('"')?,
        // 引用符の無い ij,jk->ik
        None => {
            let arrow = inner.find("->")?;
            inner.split_at(arrow + inner[arrow..].find(',')?)
        }
    };
    let list = split_args(rest.trim_start().strip_prefix(',')?)?.into_iter().map(|a| a.text).collect();
    Some((rule.chars().filter(|c| !c.is_whitespace()).collect(), list))
}

/// 文字だけの番号の並び（数や式が混ざれば None）
fn letters_of(text: &str) -> Option<Vec<String>> {
    let s = Scan::new(text)?;
    let mut out = Vec::new();
    for k in 0..s.len_tokens() {
        match s.tok(k)? {
            Tok::Comma => {}
            Tok::Var(v) => out.push(v.clone()),
            Tok::Const(Constant::I) => out.push("i".into()),
            Tok::Const(Constant::E) => out.push("e".into()),
            // 番号の並び li・ln などが関数の名前と同じ字になる
            Tok::Func(_) => out.extend(s.chars(s.start(k), s.end(k)).trim().chars().map(String::from)),
            _ => return None,
        }
    }
    Some(out)
}

/// 番号の `i_1` を、名前 `{i}_1` に（i は虚数単位の字句になる）
fn plain_i(text: &str) -> String {
    let c: Vec<char> = text.chars().collect();
    let mut out = String::new();
    for (k, x) in c.iter().enumerate() {
        let digit = c.get(k + 1) == Some(&'_') && c.get(k + 2).is_some_and(char::is_ascii_digit);
        // {pi}・{xi}・pi・phi・psi の i ではない
        let word = k > 0 && (matches!(c[k - 1], 'p' | 'h' | 's' | 'x') || c[..k].iter().rposition(|x| *x == '{') > c[..k].iter().rposition(|x| *x == '}'));
        if *x == 'i' && digit && !word { out.push_str("{i}") } else { out.push(*x) }
    }
    out
}

/// 文に出てくる名前
fn names_in(text: &str) -> Vec<String> {
    Scan::new(text).map(|s| (0..s.len_tokens()).filter_map(|k| if let Some(Tok::Var(v)) = s.tok(k) { Some(v.clone()) } else { None }).collect()).unwrap_or_default()
}

/// 文の一部の読み
struct Part {
    /// まとめる順（数だけなら None）
    tree: Option<Tree>,
    /// 括弧が順を 1 つに決めているか
    fixed: bool,
    kind: Kind,
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Number,
    /// 番号を書いた式
    Lettered,
    /// 行列の積（左の番号・右の番号。縦ベクトルは右が無い）
    Matrix(Option<usize>, Option<usize>),
}

struct Reader<'a> {
    page: &'a Page<'a>,
    s: &'a Scan,
    command: bool,
    out: Reading,
    /// 開いている Σ の番号
    scopes: Vec<(String, usize)>,
    free: Vec<(String, usize)>,
    sums: bool,
}

impl Reader<'_> {
    fn letter(&mut self, name: &str, summed: bool, range: Option<(String, String)>) -> usize {
        self.out.letters.push(Letter { name: name.into(), summed, range });
        self.out.letters.len() - 1
    }

    fn look_up(&mut self, name: &str) -> usize {
        if let Some(x) = self.scopes.iter().rev().chain(&self.free).find(|x| x.0 == name) {
            return x.1;
        }
        let k = self.letter(name, false, None);
        self.free.push((name.into(), k));
        k
    }

    /// 字句 `from`〜`to` の、`+` の無い積
    fn product(&mut self, from: usize, to: usize) -> Result<Part, String> {
        let mut parts: Vec<Part> = Vec::new();
        let depth = self.scopes.len();
        let mut k = from;
        while k < to {
            match self.s.tok(k) {
                Some(Tok::Star | Tok::Ast) => k += 1,
                Some(Tok::Minus) if k == from => {
                    self.out.coefficients.push("-1".into());
                    k += 1;
                }
                Some(Tok::Num(_)) => {
                    let (a, b) = (self.s.start(k), self.s.end(k));
                    self.out.coefficients.push(self.s.chars(a, b).trim().to_string());
                    k += 1;
                }
                // 前に掛けた分数・根号 \frac{1}{2}・\sqrt2・π
                Some(Tok::Const(_) | Tok::LParen | Tok::Func(_)) if self.constant(k).is_some() => {
                    let end = self.constant(k).unwrap_or(k + 1);
                    self.out.coefficients.push(self.s.chars(self.s.start(k), self.s.end(end - 1)).trim().to_string());
                    k = end;
                }
                Some(Tok::Op(o)) if o == "sum" || o == "sumset" => {
                    let end = self.closing(k + 1)?;
                    if o == "sum" { self.ranged(k + 1, end)? } else { self.conditioned(k + 1, end)? }
                    self.sums = true;
                    k = end + 1;
                }
                Some(Tok::Op(o)) if o == "cdiff" => {
                    let end = self.closing(k + 1)?;
                    self.diagonal(k + 1, end)?;
                    k = end + 1;
                }
                Some(Tok::Op(o)) if o == "tr" => {
                    let end = if self.s.tok(k + 1) == Some(&Tok::LParen) { self.closing(k + 1)? + 1 } else { k + 2 };
                    let mut p = if self.s.tok(k + 1) == Some(&Tok::LParen) { self.product(k + 2, end - 1)? } else { self.product(k + 1, end)? };
                    let Kind::Matrix(Some(l), Some(r)) = p.kind else { return Err("tr の中には、行と列のある行列の積を書いてください".into()) };
                    self.unify(l, r);
                    self.out.letters[l].summed = true;
                    p.kind = Kind::Matrix(None, None);
                    parts.push(p);
                    k = end;
                }
                Some(Tok::LParen) => {
                    let (end, first) = (self.closing(k)?, self.out.tensors.len());
                    let p = self.product(k + 1, end)?;
                    let (p, next) = self.raised(p, first, end + 1)?;
                    parts.push(p);
                    k = next;
                }
                // 共役 \overline{A}・\overline{A_{ij}B_{jk}}
                Some(Tok::Func(crate::functions::Func::Conj)) if self.s.tok(k + 1) == Some(&Tok::LParen) => {
                    let (end, first, numbers) = (self.closing(k + 1)?, self.out.tensors.len(), self.out.coefficients.len());
                    let p = self.product(k + 2, end)?;
                    if self.out.coefficients.len() > numbers {
                        return Err("共役の線の中の数は、線の外に出して書いてください".into());
                    }
                    self.out.tensors[first..].iter_mut().for_each(|t| t.conj = !t.conj);
                    let (p, next) = self.raised(p, first, end + 1)?;
                    parts.push(p);
                    k = next;
                }
                // 式に付けた番号 (R^{-1})_{bc}・(AB)_{ij}
                Some(Tok::Op(o)) if o == "falling" => {
                    let end = self.closing(k + 1)?;
                    parts.push(self.entry(k + 1, end)?);
                    k = end + 1;
                }
                Some(Tok::Var(v)) => {
                    let v = v.clone();
                    let lettered = self.s.tok(k + 1) == Some(&Tok::Sub) || self.upper(k + 1).is_some();
                    if lettered {
                        let (p, next) = self.lettered(&v, k + 1)?;
                        parts.push(p);
                        k = next;
                    } else if self.page.params.contains_key(&v) || self.is_number(&v) {
                        self.out.coefficients.push(written(&v));
                        k += 1;
                    } else {
                        k = self.matrices(&v, k + 1, &mut parts)?;
                    }
                }
                _ => {
                    let a = self.s.start(k);
                    return Err(format!("「{}」はテンソルの図にできません。番号の付いたテンソルか行列の、積と Σ だけで書いてください", self.s.chars(a, self.s.end(k)).trim()));
                }
            }
        }
        self.scopes.truncate(depth);
        self.joined(parts)
    }

    fn closing(&self, k: usize) -> Result<usize, String> {
        (self.s.tok(k) == Some(&Tok::LParen)).then(|| self.s.close(k)).flatten().ok_or_else(|| "括弧が閉じていません".into())
    }

    /// 括弧に付いた $(AB)^T$・$(AB)^*$・$(A^T)^{-1}$。転置した積は、並びも逆にする（$B^TA^T$）。`first` は括弧の中の初めのテンソル
    fn raised(&mut self, mut p: Part, first: usize, mut k: usize) -> Result<(Part, usize), String> {
        while let Some((power, next)) = self.power(k) {
            let conj = self.adjoint(&power);
            match p.kind {
                Kind::Matrix(l, r) if power == "T" || conj => {
                    p.kind = Kind::Matrix(r, l);
                    let own = &mut self.out.tensors[first..];
                    for t in own.iter_mut() {
                        t.turned = !t.turned;
                        t.conj ^= conj;
                    }
                    own.reverse();
                    let last = first + self.out.tensors.len() - 1;
                    p.tree = p.tree.map(|t| mirrored(t, last));
                }
                Kind::Matrix(Some(_), Some(_)) if power == "-1" && self.out.tensors.len() == first + 1 => self.out.tensors[first].inverse ^= true,
                _ => return Err(format!("括弧の {power} 乗は、テンソルの図にできません（転置と、行列 1 つの逆行列だけ使えます）")),
            }
            k = next;
        }
        Ok((p, k))
    }

    /// 共役転置の印（H は、決めた名前でないときだけ）
    fn adjoint(&self, power: &str) -> bool {
        matches!(power, "∗" | "*" | "†") || power == "H" && !self.page.known("H") && !self.page.params.contains_key("H")
    }

    /// `@falling(R^(-1),bc)`: 行列の式の成分 $(R^{-1})_{bc}$
    fn entry(&mut self, open: usize, close: usize) -> Result<Part, String> {
        let mut depth = 0i32;
        let comma = (open + 1..close).find(|k| {
            depth += i32::from(self.s.tok(*k) == Some(&Tok::LParen)) - i32::from(self.s.tok(*k) == Some(&Tok::RParen));
            depth == 0 && self.s.tok(*k) == Some(&Tok::Comma)
        });
        let comma = comma.ok_or("番号を読めません")?;
        let first = self.out.tensors.len();
        let mut p = self.product(open + 1, comma)?;
        let Kind::Matrix(l, r) = p.kind else { return Err("括弧に番号を付けられるのは、行列の積だけです".into()) };
        let ends: Vec<usize> = l.into_iter().chain(r).collect();
        let given = self.indices(comma + 1, close)?;
        if ends.len() != given.len() {
            return Err(format!("軸が {} 本の式に、番号が {} 個付いています", ends.len(), given.len()));
        }
        for (end, axis) in ends.into_iter().zip(given) {
            match axis {
                Axis::Letter(k) => self.unify(k, end),
                Axis::Fixed(_) => self.out.tensors.iter_mut().flat_map(|t| &mut t.axes).filter(|x| **x == Axis::Letter(end)).for_each(|x| *x = axis),
            }
        }
        // 転置は、番号の順が表している
        self.out.tensors[first..].iter_mut().for_each(|t| t.turned = false);
        p.kind = Kind::Lettered;
        Ok(p)
    }

    /// 字句 `k` から始まる、テンソルの無い数（`((1)/(2))`・`sqrt(2)`・`pi`。後ろのべきも）の、次の字句
    fn constant(&self, k: usize) -> Option<usize> {
        let mut end = match self.s.tok(k)? {
            Tok::Const(_) => k + 1,
            Tok::LParen => self.s.close(k)? + 1,
            Tok::Func(_) if self.s.tok(k + 1) == Some(&Tok::LParen) => self.s.close(k + 1)? + 1,
            _ => return None,
        };
        if self.s.tok(end) == Some(&Tok::Caret) && self.s.tok(end + 1) == Some(&Tok::LParen) {
            end = self.s.close(end + 1)? + 1;
        }
        let plain = |t: &Tok| match t {
            Tok::Num(_) | Tok::Const(_) | Tok::Func(_) | Tok::Plus | Tok::Minus | Tok::Star | Tok::Slash | Tok::Caret | Tok::LParen | Tok::RParen => true,
            Tok::Var(v) => self.page.params.contains_key(v) || self.is_number(v),
            _ => false,
        };
        (k..end).all(|j| self.s.tok(j).is_some_and(plain)).then_some(end)
    }

    /// 決めた行が、数 1 つの名前か（`c=2`）
    fn is_number(&self, name: &str) -> bool {
        self.page.definition(name).is_some_and(|d| d.trim().parse::<f64>().is_ok())
    }

    /// 並んだ部分をつなぐ
    fn joined(&mut self, parts: Vec<Part>) -> Result<Part, String> {
        let mut out = Part { tree: None, fixed: true, kind: Kind::Number };
        let mut count = 0;
        for p in parts {
            out.kind = match (out.kind, p.kind) {
                (Kind::Number, k) | (k, Kind::Number) => k,
                (Kind::Lettered, Kind::Lettered) => Kind::Lettered,
                // 数になった積 uᵀv は、前に掛けても後ろに掛けてもよい
                (Kind::Matrix(None, None), k @ Kind::Matrix(..)) | (k @ Kind::Matrix(..), Kind::Matrix(None, None)) => k,
                (Kind::Matrix(l, a), Kind::Matrix(b, r)) => {
                    match (a, b) {
                        (Some(a), Some(b)) => {
                            self.unify(a, b);
                            self.out.letters[a].summed = true;
                        }
                        (None, None) => {}
                        _ => return Err("縦のベクトルと行列の並びの、内側の大きさが合いません（uᵀAv のように、左のベクトルを転置してください）".into()),
                    }
                    Kind::Matrix(l, r)
                }
                _ => return Err("番号を付けたテンソルと、番号の無い行列が混ざっています。どちらかの書き方にそろえてください".into()),
            };
            out.fixed &= p.fixed;
            if let Some(t) = p.tree {
                count += 1;
                out.tree = Some(match out.tree.take() {
                    None => t,
                    Some(a) => Tree::join(a, t),
                });
            }
        }
        out.fixed &= count <= 2;
        Ok(out)
    }

    /// 番号 `b` を `a` と同じものにする
    fn unify(&mut self, a: usize, b: usize) {
        if a == b {
            return;
        }
        for x in self.out.tensors.iter_mut().flat_map(|t| &mut t.axes) {
            if *x == Axis::Letter(b) {
                *x = Axis::Letter(a);
            }
        }
        for x in self.scopes.iter_mut().chain(&mut self.free).filter(|x| x.1 == b) {
            x.1 = a;
        }
        let range = self.out.letters[b].range.clone();
        let l = &mut self.out.letters[a];
        l.range = l.range.take().or(range);
    }

    /// `^(T)`・`^(-1)`・`^(3)` なら、中の文と次の字句
    fn power(&self, k: usize) -> Option<(String, usize)> {
        if self.s.tok(k) != Some(&Tok::Caret) || self.s.tok(k + 1) != Some(&Tok::LParen) {
            return None;
        }
        let end = self.s.close(k + 1)?;
        Some((self.s.chars(self.s.end(k + 1), self.s.start(end)).split_whitespace().collect(), end + 1))
    }

    /// 上に書いた番号 `T^(ij)_(k)` か
    fn upper(&self, k: usize) -> Option<usize> {
        let (_, next) = self.power(k)?;
        (self.s.tok(next) == Some(&Tok::Sub)).then_some(next)
    }

    /// 番号の並び（字句 `from`〜`to`）
    fn indices(&mut self, from: usize, to: usize) -> Result<Vec<Axis>, String> {
        let commas = (from..to).any(|k| self.s.tok(k) == Some(&Tok::Comma));
        let mut out = Vec::new();
        let mut names: Vec<Result<String, usize>> = Vec::new();
        for k in from..to {
            let text = self.s.chars(self.s.start(k), self.s.end(k));
            match self.s.tok(k) {
                Some(Tok::Comma) => {}
                Some(Tok::Num(v)) if v.fract() == 0.0 && *v >= 1.0 => {
                    if commas {
                        names.push(Err(*v as usize));
                    } else {
                        for d in text.trim().chars() {
                            match d.to_digit(10) {
                                Some(d) if d > 0 => names.push(Err(d as usize)),
                                _ => return Err(format!("番号は 1 から数えます。「{}」は番号にできません", text.trim())),
                            }
                        }
                    }
                }
                Some(Tok::Var(v)) => names.push(Ok(v.clone())),
                Some(Tok::Const(Constant::I)) => names.push(Ok("i".into())),
                Some(Tok::Const(Constant::E)) => names.push(Ok("e".into())),
                Some(Tok::Prime) => match names.last_mut() {
                    Some(Ok(n)) => n.push('\''),
                    _ => return Err("番号の書き方を読めません".into()),
                },
                // 番号の並び ln などが関数の名前と同じ字になる
                Some(Tok::Func(_)) if text.trim().chars().all(|c| c.is_ascii_lowercase()) => names.extend(text.trim().chars().map(|c| Ok(c.to_string()))),
                _ => return Err(format!("番号の式「{}」は、テンソルの図にできません（番号は文字か数だけ）", self.s.chars(self.s.start(from), self.s.end(to - 1)).trim())),
            }
        }
        for n in names {
            out.push(match n {
                Ok(n) => Axis::Letter(self.look_up(&n)),
                Err(v) => Axis::Fixed(v),
            });
        }
        if out.is_empty() { Err("番号がありません".into()) } else { Ok(out) }
    }

    /// 番号を付けたテンソル `A_(ij)`・`A_(ij)^((1))`・`T_(k)^(ij)`。`k` は名前の次の字句
    fn lettered(&mut self, name: &str, mut k: usize) -> Result<(Part, usize), String> {
        let (mut above, mut below, mut label, mut turned, mut times) = (Vec::new(), Vec::new(), String::new(), false, 1);
        loop {
            let end = match (self.s.tok(k), self.s.tok(k + 1)) {
                (Some(Tok::Sub), Some(Tok::LParen)) if below.is_empty() => {
                    let end = self.closing(k + 1)?;
                    below = self.indices(k + 2, end)?;
                    end
                }
                (Some(Tok::Caret), Some(Tok::LParen)) => {
                    let end = self.closing(k + 1)?;
                    let inner = self.power(k).map(|p| p.0).unwrap_or_default();
                    if self.s.tok(k + 2) == Some(&Tok::LParen) && self.s.close(k + 2) == Some(end - 1) {
                        label = inner[1..inner.len() - 1].to_string();
                    } else if inner == "T" {
                        turned = true;
                    } else if matches!(inner.as_str(), "∗" | "*" | "†") {
                        let n = shown_name(name);
                        return Err(format!("{n}^{inner} に番号を付けた形は、成分の共役とも、共役転置の成分とも読めます。$\\overline{{{n}_{{ij}}}}$ か $({n}^*)_{{ij}}$ と書いてください"));
                    } else if let Some(n) = inner.parse::<usize>().ok().filter(|n| self.sums && times == 1 && !below.is_empty() && (2..=64).contains(n)) {
                        // 成分のべき A_{ij}² は、同じテンソルを同じ番号で並べたもの
                        times = n;
                    } else if self.command && above.is_empty() && inner.contains(char::is_alphabetic) {
                        above = self.indices(k + 2, end)?;
                    } else {
                        return Err(format!("成分のべき {}^{inner} は、テンソルの図にできません", shown_name(name)));
                    }
                    end
                }
                _ => break,
            };
            k = end + 1;
        }
        let mut axes: Vec<Axis> = above.into_iter().chain(below).collect();
        if turned {
            // (Aᵀ)_{ij} = A_{ji}
            if axes.len() != 2 {
                return Err("転置は、番号が 2 つのときだけ使えます".into());
            }
            axes.reverse();
        }
        let first = self.out.tensors.len();
        self.out.tensors.extend(vec![Tensor { name: name.into(), label, turned: false, inverse: false, conj: false, axes }; times]);
        let tree = (first + 1..first + times).fold(Tree::Leaf(first), |t, k| Tree::join(t, Tree::Leaf(k)));
        Ok((Part { tree: Some(tree), fixed: times <= 2, kind: Kind::Lettered }, k))
    }

    /// 番号の無い行列・ベクトル `A`・`A^(T)`・`A^(-1)`・`A^(3)`
    fn matrices(&mut self, name: &str, mut k: usize, parts: &mut Vec<Part>) -> Result<usize, String> {
        let axes = self.page.axes_of(name)?;
        let (mut turned, mut inverse, mut conj, mut times) = (false, false, false, 1);
        // 上だけに書いた番号 g^{jk}（文字 1 つの A^n は、べきと紛れるので読まない）
        if let Some((p, next)) = self.power(k).filter(|(p, _)| self.command && p.chars().count() > 1 && p.chars().all(|c| c.is_ascii_lowercase() || c == ',')) {
            if !p.split(',').any(|n| self.page.params.contains_key(n)) {
                let above = self.indices(k + 2, next - 1)?;
                self.out.tensors.push(Tensor { name: name.into(), label: String::new(), turned, inverse, conj, axes: above });
                parts.push(Part { tree: Some(Tree::Leaf(self.out.tensors.len() - 1)), fixed: true, kind: Kind::Lettered });
                return Ok(next);
            }
        }
        while let Some((p, next)) = self.power(k) {
            match (p.as_str(), axes) {
                ("T", _) => turned = !turned,
                (m, _) if self.adjoint(m) => (turned, conj) = (!turned, !conj),
                ("-1", 2) => inverse = !inverse,
                (n, 2) if times == 1 && n.trim_start_matches('-').parse::<usize>().is_ok_and(|n| (1..=64).contains(&n)) => {
                    inverse ^= n.starts_with('-');
                    times = n.trim_start_matches('-').parse().unwrap_or(1);
                }
                _ => return Err(format!("{}^({p}) は、テンソルの図にできません", shown_name(name))),
            }
            k = next;
        }
        for _ in 0..times {
            let (l, r) = (self.letter("", false, None), (axes == 2).then(|| self.letter("", false, None)));
            let (own, kind) = match (r, turned) {
                (Some(r), false) => (vec![l, r], Kind::Matrix(Some(l), Some(r))),
                (Some(r), true) => (vec![r, l], Kind::Matrix(Some(l), Some(r))),
                (None, false) => (vec![l], Kind::Matrix(Some(l), None)),
                (None, true) => (vec![l], Kind::Matrix(None, Some(l))),
            };
            self.out.tensors.push(Tensor { name: name.into(), label: String::new(), turned, inverse, conj, axes: own.into_iter().map(Axis::Letter).collect() });
            parts.push(Part { tree: Some(Tree::Leaf(self.out.tensors.len() - 1)), fixed: true, kind });
        }
        Ok(k)
    }

    /// `@sum(j,1,3)`
    fn ranged(&mut self, open: usize, close: usize) -> Result<(), String> {
        let args = self.s.arguments(open, close);
        let [name, from, to] = args.as_slice() else { return Err("Σ の範囲を読めません".into()) };
        let k = self.letter(&letter_name(name), true, Some((from.clone(), to.clone())));
        self.scopes.push((letter_name(name), k));
        Ok(())
    }

    /// `@sumset((j,k); ⊤)`・`@sumset((j,k); 1<=j<=3,1<=k<=4)`・`@sumset(j; j∈⦃1,2⦄)`
    fn conditioned(&mut self, open: usize, close: usize) -> Result<(), String> {
        let text = self.s.chars(self.s.end(open), self.s.start(close));
        let (names, conditions) = text.split_once(';').ok_or("Σ の範囲を読めません")?;
        let names = names.trim().trim_start_matches('(').trim_end_matches(')');
        for n in names.split(',') {
            let name = letter_name(n);
            let k = self.letter(&name, true, None);
            self.scopes.push((name, k));
        }
        for c in split_args(conditions).unwrap_or_default().into_iter().map(|a| a.text).filter(|c| c != "⊤") {
            let unknown = || format!("Σ の条件「{c}」は、テンソルの図にできません（1 ≤ j ≤ 3 の形の範囲だけ）");
            let (name, range) = if let Some((n, set)) = c.split_once('∈') {
                let items = set.trim().strip_prefix('⦃').and_then(|s| s.strip_suffix('⦄')).ok_or_else(unknown)?;
                let items: Vec<&str> = items.split(',').map(str::trim).collect();
                let run = items.iter().enumerate().all(|(k, v)| v.parse::<usize>() == items[0].parse::<usize>().map(|a| a + k));
                if !run || items[0].parse::<usize>().is_err() {
                    return Err(unknown());
                }
                (letter_name(n), (items[0].to_string(), items[items.len() - 1].to_string()))
            } else {
                let p: Vec<&str> = c.split("<=").collect();
                let [a, n, b] = p.as_slice() else { return Err(unknown()) };
                (letter_name(n), (a.trim().to_string(), b.trim().to_string()))
            };
            let at = self.scopes.iter().rev().find(|x| x.0 == name).ok_or_else(unknown)?.1;
            self.out.letters[at].range = Some(range);
        }
        Ok(())
    }

    /// $\delta_{abc}$: 番号を 1 つにまとめる
    fn diagonal(&mut self, open: usize, close: usize) -> Result<(), String> {
        let axes = self.indices(open + 1, close)?;
        let letters: Vec<usize> = axes.iter().filter_map(|a| if let Axis::Letter(k) = a { Some(*k) } else { None }).collect();
        if letters.len() != axes.len() || letters.len() < 2 {
            return Err("δ の番号は、2 つ以上の文字で書いてください".into());
        }
        let open_letters = letters.iter().filter(|k| !self.out.letters[**k].summed).count();
        if open_letters > 1 || !self.command && open_letters > 0 || !self.sums {
            return Err("δ の番号のうち、外に出るもの（Σ で足さないもの）は 1 つまでにしてください".into());
        }
        self.out.merged.push(letters.iter().map(|k| self.out.letters[*k].name.clone()).collect());
        let first = letters.iter().copied().find(|k| !self.out.letters[*k].summed).unwrap_or(letters[0]);
        letters.iter().for_each(|k| self.unify(first, *k));
        Ok(())
    }

    fn finish(mut self, part: Part) -> Result<Reading, String> {
        if self.out.tensors.is_empty() {
            return Err("テンソルがありません。$A_{ij}$ のように番号を付けるか、行列の積で書いてください".into());
        }
        let lettered = part.kind == Kind::Lettered;
        let used: Vec<usize> = self.out.tensors.iter().flat_map(|t| &t.axes).filter_map(|a| if let Axis::Letter(k) = a { Some(*k) } else { None }).collect();
        if lettered && !self.sums {
            if !self.command {
                return Err("Σ がありません".into());
            }
            self.out.implied = true;
            for (k, l) in self.out.letters.iter_mut().enumerate() {
                l.summed = used.iter().filter(|u| **u == k).count() > 1;
            }
        }
        // 使っていない番号を外して、番号を詰める（出てくる順）
        let mut order: Vec<usize> = Vec::new();
        used.iter().for_each(|k| {
            if !order.contains(k) {
                order.push(*k);
            }
        });
        if let Some(l) = self.scopes.iter().map(|s| s.1).chain(0..self.out.letters.len()).find(|k| self.out.letters[*k].summed && !order.contains(k) && self.out.letters[*k].range.is_some() && self.out.merged.is_empty()) {
            return Err(format!("Σ の番号 {} を持つテンソルがありません", shown_name(&self.out.letters[l].name)));
        }
        let place = |k: usize| order.iter().position(|x| *x == k).unwrap_or(0);
        let mut out = self.out;
        out.matrix = !lettered;
        out.open = match part.kind {
            Kind::Matrix(l, r) => l.iter().chain(&r).map(|k| place(*k)).collect(),
            _ => (0..order.len()).filter(|k| !out.letters[order[*k]].summed).collect(),
        };
        out.tensors.iter_mut().flat_map(|t| &mut t.axes).for_each(|a| {
            if let Axis::Letter(k) = a {
                *k = place(*k);
            }
        });
        out.letters = order.iter().map(|k| out.letters[*k].clone()).collect();
        if !out.matrix {
            // (AB)_{ij} の中の、字の無い番号
            let taken: Vec<String> = out.letters.iter().map(|l| l.name.clone()).collect();
            let mut free = ('a'..='z').chain('A'..='Z').map(String::from).filter(|n| !taken.contains(n));
            out.letters.iter_mut().filter(|l| l.name.is_empty()).for_each(|l| l.name = free.next().unwrap_or_else(|| "?".into()));
        }
        if out.matrix {
            // 鎖に沿って i, j, k, …
            const NAMES: [&str; 12] = ["i", "j", "k", "l", "m", "n", "p", "q", "r", "s", "a", "b"];
            for (k, l) in out.letters.iter_mut().enumerate() {
                l.name = NAMES.get(k).map_or_else(|| format!("i{}", k + 1), |n| n.to_string());
            }
        }
        out.written = part.tree.filter(|_| part.fixed && out.tensors.len() > 2);
        Ok(out)
    }
}

/// 左右を逆にした順。テンソル k は、`last` − k に
fn mirrored(t: Tree, last: usize) -> Tree {
    match t {
        Tree::Leaf(k) => Tree::Leaf(last - k),
        Tree::Join(a, b) => Tree::join(mirrored(*b, last), mirrored(*a, last)),
    }
}

/// Σ の下の名前 `j`・`{alpha}_1` の、定義の名前の形
fn letter_name(text: &str) -> String {
    crate::views::unwritten(text)
}

/// 画面の文に書く名前
pub(crate) fn shown_name(name: &str) -> String {
    let (base, primes) = name.split_at(name.find('\'').unwrap_or(name.len()));
    format!("{}{}", crate::expand::screen_name(base.strip_prefix("vec_").unwrap_or(base)), "′".repeat(primes.len()))
}

// ---------------------------------------------------------------------------
// 大きさ・費用・値
// ---------------------------------------------------------------------------

/// 番号の大きさ
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Size {
    Known(Nat),
    /// 宣言の文字 $A\in\mathbb R^{m\times n}$ の m（数が決まっていない）
    Written(String),
    Unknown,
}

/// 多倍長の個数
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Big(pub Nat);

impl Count for Big {
    fn of(v: u128) -> Big {
        Big(Nat::from(v))
    }
    fn plus(&self, o: &Big) -> Big {
        Big(&self.0 + &o.0)
    }
    fn times(&self, o: &Big) -> Big {
        Big(&self.0 * &o.0)
    }
}

/// 順の選び方
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Pick {
    Products,
    Middle,
    Left,
    Written,
}

impl Pick {
    pub(crate) fn key(self) -> &'static str {
        match self {
            Pick::Products => "products",
            Pick::Middle => "middle",
            Pick::Left => "left",
            Pick::Written => "written",
        }
    }
}

/// 選んだ順の、最小だと言えるところ
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Proof {
    /// 全部の順の中で最小
    Whole,
    /// 並びを変えない括弧の付け方の中で最小
    Brackets,
    /// 候補
    Guess,
}

/// 大きさの決まった（または決まっていない）ネットワーク
pub(crate) struct Facts {
    pub sizes: Vec<Size>,
    /// 全部の大きさが数なら、費用の計算に使う形
    pub net: Option<Net<Big>>,
    /// 大きさに依らない形（順の手・番号だけを見る）
    pub shape: Net<u128>,
    /// 成分（全部のテンソルが決まっているとき。数で書いた番号は取り出した後）
    data: Option<Vec<Vec<Term>>>,
    decimal: bool,
    /// 成分の決まっていないテンソルの名前
    pub missing: Vec<String>,
}

/// 値
pub(crate) struct Value {
    /// 外に出る番号の行優先に並べた成分
    pub items: Vec<Term>,
    pub shape: Vec<usize>,
    pub decimal: bool,
    /// 全部の順で計算して同じだと確かめた数（確かめていなければ None）
    pub checked: Option<usize>,
}

impl Shown {
    /// 番号の大きさと成分を、定義・宣言・Σ の範囲から決める。食い違えば誤り
    pub(crate) fn facts(&self, params: &Params) -> Result<Facts, String> {
        let r = &self.reading;
        let mut found: Vec<Option<(Size, String)>> = vec![None; r.letters.len()];
        let mut blocks: Vec<Option<Block>> = Vec::new();
        let (mut decimal, mut missing) = (false, Vec::new());
        for ((t, declared), sign) in r.tensors.iter().zip(&self.declared).zip(&self.signs) {
            let name = shown_name(&t.name);
            let (sizes, block) = match declared {
                // 軸が n 本なら、番号は 1 から n
                _ if *sign => {
                    let n = t.axes.len();
                    (Some(vec![Size::Known(Nat::from(n)); n]), Some((vec![n; n], (n <= 5).then(|| signs(n)))))
                }
                Some(d) => (Some(d.iter().map(|s| size_of(s, params)).collect::<Result<Vec<_>, _>>()?), None),
                None if !t.label.is_empty() => (None, None),
                None => {
                    let block = components(t, params)?;
                    (block.as_ref().map(|b| b.0.iter().map(|n| Size::Known(Nat::from(*n))).collect()), block)
                }
            };
            if let Some(sizes) = sizes {
                if sizes.len() != t.axes.len() {
                    return Err(format!("{name} は軸が {} 本なのに、番号が {} 個付いています", sizes.len(), t.axes.len()));
                }
                for (a, size) in t.axes.iter().zip(sizes) {
                    match a {
                        Axis::Fixed(v) => {
                            if matches!(&size, Size::Known(n) if *n < Nat::from(*v)) {
                                return Err(format!("{name} のその軸の大きさは {} なので、番号 {v} はありません", size_words(&size)));
                            }
                        }
                        Axis::Letter(k) => match &found[*k] {
                            None => found[*k] = Some((size, name.clone())),
                            Some((old, from)) => match (old, &size) {
                                (Size::Known(x), Size::Known(y)) if x != y => {
                                    let what = if r.matrix { "つなぐ所の大きさ".to_string() } else { format!("番号 {} の大きさ", shown_name(&r.letters[*k].name)) };
                                    return Err(format!("{what}が合いません（{from} では {x}、{name} では {y}）"));
                                }
                                (Size::Written(_), Size::Known(_)) => found[*k] = Some((size, name.clone())),
                                _ => {}
                            },
                        },
                    }
                }
            }
            if block.is_none() && !missing.contains(&name) {
                missing.push(name);
            }
            decimal |= block.is_some() && !sign && crate::exact::evaluate_term(&written(&t.name), params).is_ok_and(|x| x.1);
            blocks.push(block);
        }
        // Σ に書いた範囲
        let mut starts = vec![1usize; r.letters.len()];
        for (k, l) in r.letters.iter().enumerate() {
            let Some((from, to)) = &l.range else { continue };
            let name = shown_name(&l.name);
            let (Size::Known(a), to) = (size_of(from, params).unwrap_or(Size::Unknown), size_of(to, params)?) else { return Err(format!("番号 {name} の範囲の始まり {from} は、1 以上の整数にしてください")) };
            let one = Nat::ONE;
            match (&to, &found[k]) {
                (Size::Known(b), old) => {
                    if *b < a {
                        return Err(format!("番号 {name} の範囲 {a} ≤ {name} ≤ {b} は空です"));
                    }
                    if let Some((Size::Known(n), from)) = old {
                        if n < b {
                            return Err(format!("番号 {name} は {b} まで動きますが、{from} のその軸の大きさは {n} です"));
                        }
                    }
                    starts[k] = usize::try_from(&a).unwrap_or(usize::MAX);
                    found[k] = Some((Size::Known(b - &a + &one), "Σ".into()));
                }
                (size, None) if a == one => found[k] = Some((size.clone(), "Σ".into())),
                _ => {}
            }
        }
        let sizes: Vec<Size> = found.into_iter().map(|f| f.map_or(Size::Unknown, |f| f.0)).collect();
        let axes: Vec<Vec<usize>> = r.tensors.iter().map(|t| t.axes.iter().filter_map(|a| if let Axis::Letter(k) = a { Some(*k) } else { None }).collect()).collect();
        let known: Option<Vec<Big>> = sizes.iter().map(|s| if let Size::Known(n) = s { Some(Big(n.clone())) } else { None }).collect();
        let data = blocks
            .into_iter()
            .zip(&r.tensors)
            .map(|(b, t)| {
                let (shape, items) = b?;
                Some(cut(&shape, &items?, t, &sizes, &starts))
            })
            .collect::<Option<Vec<_>>>();
        let net = known.map(|sizes| Net { axes: axes.clone(), sizes, open: r.open.clone() });
        let shape = Net { axes, sizes: vec![2; r.letters.len()], open: r.open.clone() };
        Ok(Facts { sizes, net, shape, data, decimal, missing })
    }
}

/// 並べ替えの符号 $\varepsilon$ の成分（軸 n 本、行優先）
fn signs(n: usize) -> Vec<Term> {
    (0..n.pow(n as u32))
        .map(|k| {
            let at: Vec<usize> = (0..n).rev().map(|j| k / n.pow(j as u32) % n).collect();
            let pairs = || (0..n).flat_map(|a| (a + 1..n).map(move |b| (a, b)));
            let turned = pairs().filter(|(a, b)| at[*a] > at[*b]).count();
            Term::int(if pairs().any(|(a, b)| at[a] == at[b]) { 0 } else if turned % 2 == 0 { 1 } else { -1 })
        })
        .collect()
}

/// 数で書いた番号を取り出し、文字の番号を範囲の分だけ残した成分
fn cut(shape: &[usize], items: &[Term], t: &Tensor, sizes: &[Size], starts: &[usize]) -> Vec<Term> {
    let mut places = vec![0usize];
    for (a, n) in t.axes.iter().zip(shape) {
        let range = match a {
            Axis::Fixed(v) => v - 1..*v,
            Axis::Letter(k) => {
                let len = if let Size::Known(m) = &sizes[*k] { usize::try_from(m).unwrap_or(*n) } else { *n };
                starts[*k] - 1..starts[*k] - 1 + len
            }
        };
        places = places.iter().flat_map(|p| range.clone().map(move |v| p * n + v)).collect();
    }
    places.into_iter().map(|p| items[p].clone()).collect()
}

/// 大きさの文の値。数・スライダーで決まれば数、決まっていない文字なら、その字のまま
fn size_of(text: &str, params: &Params) -> Result<Size, String> {
    let text = text.trim();
    let bad = || format!("大きさ {text} は、1 以上の整数にしてください");
    if !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit()) {
        let n: Nat = text.parse().map_err(|_| bad())?;
        return if n == Nat::ZERO { Err(bad()) } else { Ok(Size::Known(n)) };
    }
    let used = crate::expand::isolated(|| crate::exact::evaluate_term(text, params));
    crate::views::note_sliders(text, params);
    match used {
        Ok((t, _)) => match t.as_rat() {
            Some(q) => {
                let whole = num::as_int(q).and_then(|n| Nat::try_from(n).ok()).filter(|n| *n != Nat::ZERO);
                whole.map(Size::Known).ok_or_else(bad)
            }
            None => Ok(Size::Written(text.into())),
        },
        Err(_) => Ok(Size::Written(text.into())),
    }
}

pub(crate) fn size_words(s: &Size) -> String {
    match s {
        Size::Known(n) => grouped(n),
        Size::Written(t) => t.trim_matches(['{', '}']).replace('*', "·"),
        Size::Unknown => "未定".into(),
    }
}

/// 3 桁ごとの区切り
pub(crate) fn grouped(n: &Nat) -> String {
    let d = n.to_string();
    let mut out = String::new();
    for (k, c) in d.chars().enumerate() {
        if k > 0 && (d.len() - k) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// 形と、行優先の成分（式のまま計算できなければ、形だけ）
type Block = (Vec<usize>, Option<Vec<Term>>);

/// 決めた行列・ベクトルの、形と成分（逆行列・共役にした後）。決めた行が無ければ None
fn components(t: &Tensor, params: &Params) -> Result<Option<Block>, String> {
    let mut block = plain_components(t, params)?;
    if let Some((_, Some(items))) = block.as_mut().filter(|_| t.conj) {
        for x in items {
            *x = match term::re_im(x) {
                Some((re, im)) => term::add(vec![re, term::mul(vec![Term::int(-1), Term::Atom(term::Atom::I), im])]),
                None => term::call(crate::functions::Func::Conj, vec![x.clone()]),
            };
        }
    }
    Ok(block)
}

fn plain_components(t: &Tensor, params: &Params) -> Result<Option<Block>, String> {
    let name = shown_name(&t.name);
    let text = written(&t.name);
    // 添字つきのテンソルの行（軸 3 本から・断面で決めたもの）
    if crate::expand::current_defs().get(&t.name).is_none() || t.axes.len() > 2 {
        return tensor(&t.name);
    }
    crate::expand::note_used(&t.name);
    let e = crate::expand::isolated(|| {
        let e = crate::parser::parse_with(&text, &crate::expand::names()).map_err(|e| e.to_string())?;
        crate::expand::expand(&e, params)
    })?;
    let Some(m) = Mat::of(&e) else {
        return Err(format!("{name} は、行列でもベクトルでもありません"));
    };
    let vector = m.cols == 1 && matches!(e, Expr::Tuple(_));
    // 番号が 2 つ付いた n×1 の行列
    let vector = vector && t.axes.len() == 1;
    let shape = if vector { vec![m.rows] } else { vec![m.rows, m.cols] };
    let Ok((exact, _)) = crate::expand::isolated(|| crate::exact::evaluate_term(&text, params)) else {
        // 形だけは決まる
        return Ok(Some((shape, None)));
    };
    let Some(mut e) = EMat::of_term(&exact).filter(|e| e.rows == m.rows && e.cols == m.cols) else { return Ok(Some((shape, None))) };
    if t.inverse {
        if e.rows != e.cols {
            return Err(format!("{name} は {}×{} なので、逆行列はありません", e.rows, e.cols));
        }
        if matrix::det(&e).is_ok_and(|d| matrix::is_zero(&d)) {
            return Err(format!("{name} は行列式が 0 なので、逆行列はありません"));
        }
        e = matrix::inverse(&e).map_err(|_| format!("{name} の逆行列を計算できません"))?;
    }
    Ok(Some((shape, Some(e.a))))
}

/// テンソルの行で決めたものの、形と成分。未定の成分があれば形だけ
fn tensor(name: &str) -> Result<Option<Block>, String> {
    let Some(found) = super::read(&written(name)) else { return Ok(None) };
    let t = found.map_err(|e| e.text())?;
    crate::expand::note_used(name);
    let cells = (t.count() <= num::Int::from(WORTH)).then(|| t.cells().ok()).flatten();
    Ok(Some((t.shape().to_vec(), cells)))
}

impl Facts {
    pub(crate) fn count(&self) -> usize {
        self.shape.axes.len()
    }

    /// 選んだ順。最小の順は、大きさが数で決まっているときだけ
    pub(crate) fn order(&self, pick: Pick, r: &Reading) -> Option<(Tree, Proof)> {
        let n = self.count();
        let tidy = |net: &Net<Big>, t: Tree| net.eased(&t.sorted());
        match pick {
            Pick::Left => Tree::from_left(n).map(|t| (t, Proof::Whole)),
            Pick::Written => r.written.clone().map(|t| (t, Proof::Whole)),
            Pick::Products | Pick::Middle => {
                let net = self.net.as_ref()?;
                if n > core::EXACT {
                    let chain = r.matrix.then(|| net.best_brackets()).flatten();
                    return chain.map(|t| (tidy(net, t), Proof::Brackets)).or_else(|| net.greedy().map(|t| (tidy(net, t), Proof::Guess)));
                }
                // 部分集合の表は、あふれないと分かれば機械の整数で作る
                let sizes: Option<Vec<u128>> = net.sizes.iter().map(|s| (s.0.bit_len() < 128).then(|| u128::try_from(&s.0).ok()).flatten()).collect();
                let small = sizes.filter(|s| core::fits(s, &net.axes)).map(|sizes| Net { axes: net.axes.clone(), sizes, open: net.open.clone() });
                fn chosen<C: Count>(net: &Net<C>, middle: bool) -> Option<Tree> {
                    if middle { net.best(net.narrowest().as_ref()) } else { net.best(None) }
                }
                let t = match &small {
                    Some(s) => chosen(s, pick == Pick::Middle),
                    None => chosen(net, pick == Pick::Middle),
                }?;
                Some((tidy(net, t), Proof::Whole))
            }
        }
    }

    /// 同時に持つ数が減るように、先に計算する枝を選んだ順（掛ける組は同じ）
    pub(crate) fn eased(&self, t: &Tree) -> Tree {
        self.net.as_ref().map_or_else(|| t.sorted(), |n| n.eased(&t.sorted()))
    }

    pub(crate) fn plan(&self, t: &Tree) -> Option<Plan<Big>> {
        self.net.as_ref().map(|n| n.plan(t))
    }

    /// 値（成分が全部決まり、計算が大きすぎないとき）
    pub(crate) fn value(&self, r: &Reading, params: &Params) -> Option<Value> {
        let data = self.data.as_ref()?;
        let net = self.net.as_ref()?;
        let sizes: Vec<u128> = net.sizes.iter().map(|s| u128::try_from(&s.0).ok()).collect::<Option<_>>()?;
        if !core::fits(&sizes, &net.axes) {
            return None;
        }
        let net = Net { axes: net.axes.clone(), sizes, open: net.open.clone() };
        let (best, _) = self.order(Pick::Products, r)?;
        let cost = |t: &Tree| {
            let p = net.plan(t);
            p.products + p.held
        };
        if cost(&best) > WORTH {
            return None;
        }
        let add = |a: &Term, b: &Term| term::add(vec![a.clone(), b.clone()]);
        let mul = |a: &Term, b: &Term| term::mul(vec![a.clone(), b.clone()]);
        let ring = Ring { zero: Term::zero(), add: &add, mul: &mul };
        let mut items = net.value(&best, data, &ring)?;
        let n = self.count();
        let mut checked = None;
        if n > 2 && n <= core::LISTED {
            let all = core::trees(n, false);
            if all.iter().map(cost).sum::<u128>() <= COMPARED {
                let same = all.iter().all(|t| net.value(t, data, &ring).is_some_and(|v| v.iter().zip(&items).all(|(a, b)| a == b || matrix::is_zero(&add(a, &term::neg(b.clone()))))));
                checked = same.then_some(all.len());
            }
        }
        for c in &r.coefficients {
            let (c, _) = crate::exact::evaluate_term(c, params).ok()?;
            items = items.iter().map(|v| mul(&c, v)).collect();
        }
        let shape = net.open.iter().map(|k| net.sizes[*k] as usize).collect();
        Some(Value { items, shape, decimal: self.decimal, checked })
    }
}

/// 宣言に書いた大きさの字（数で決まれば数）
pub(crate) fn size_text(text: &str, params: &Params) -> String {
    size_of(text, params).map_or_else(|_| text.to_string(), |s| size_words(&s))
}
