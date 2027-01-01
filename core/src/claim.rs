//! 主張の行（文書 21 の RD8。`docs/plan-catalog-reading.md` の D7〜D9）。
//!
//! 等式の並び（$\lim_{x\downarrow0}x^x = 1,\ \lim_{x\uparrow1}(1-x)^2 = 0$・$e^x = \exp x = \mathrm e^x$・$\pi \fallingdotseq 3.14$）を、
//! 連立方程式として解かずに確かめる:
//!
//! - 座標を使わない関係（定数の関係）は、両辺を計算して比べる（許す差 $10^{-9}(1 + \max(\lvert a\rvert, \lvert b\rvert))$。
//!   [`crate::equation`] の点の所属の行と同じ）。極限の $\pm\infty$ は $\pm\infty$ と等しい。全部成り立てば「成り立つ（真）」、
//!   成り立たない関係があれば「成り立たない（偽）」と、何番目の関係かと左右の値（D7）。パラメータを使えば「（n = 3 のとき）」
//! - 座標を使う等式は、表示範囲の広さの点で両辺を比べて恒等式かを確かめる。全部の関係が恒等式（と成り立つ定数の関係）なら、
//!   両辺が実数で定義される所の共通部分を塗る（D8。$\cos^{-1}x = \arccos x$ は $\lvert x\rvert \le 1$ の帯。2D 表示だけ）
//! - 恒等式でない等式が混じれば、恒等式の関係だけを除いて今の道（連立・陰関数）へ渡し、説明に「恒等式: …」
//! - $\approx$・$\fallingdotseq$（計算エンジンの文字 ≈・≒）の許す差は、書いた小数の最後の桁の半分（$\pi \fallingdotseq 3.14$ は 0.005）。
//!   小数が無ければ相対 $10^{-3}$（D9）
//!
//! 主張の行でないもの（定義の行 `a = 2`・`f(x) = …`・数列・常微分方程式・ベクトル・行列・座標を使う不等式・座標を使う関係が 1 つだけの行・
//! 論理・集合の記号のある行）は None で、今までの道に任せる。

pub(crate) mod covered;
pub(crate) mod doubt;
mod finite_points;
mod images;
mod limits;
pub(crate) mod line;
mod points;
pub(crate) mod proofs;
pub(crate) mod principal;
mod sets;
mod shapes;
pub(crate) mod vectors;

pub(crate) use images::{unfold, unfold_formula};
pub(crate) use limits::{at_integers, by_formula as convergence_by_formula, inside_by_formula as inside_convergence, limit_claim_row, steady as steady_sequence, value_text as landau_value};
pub(crate) use sets::{includes, is_set_equality, number_in, shaped, subset_row, undefined_name};

use fieldnum::trees::CollectTree as _;
use crate::equation::{coord_index, flat_view, is_param_var, Plot, Space};
use crate::eval::{Params, Program};
use crate::functions::Func;
use crate::parser::{BinOp, Chain, Expr};
use num_complex::Complex64 as C;

/// 主張の関係（`=`・`≠`・`<`・`≤`・`>`・`≥`・`≈`（`≒` も））
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rel {
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    Approx,
}

impl Rel {
    /// 左 − 右 の符号が `order` のとき、成り立つか（≈ は等しいときだけ）
    fn accepts(self, order: std::cmp::Ordering) -> bool {
        match self {
            Rel::Eq | Rel::Approx => order.is_eq(),
            Rel::Ne => order.is_ne(),
            Rel::Lt => order.is_lt(),
            Rel::Le => order.is_le(),
            Rel::Gt => order.is_gt(),
            Rel::Ge => order.is_ge(),
        }
    }

    fn symbol(self) -> &'static str {
        match self {
            Rel::Eq => "=",
            Rel::Ne => "≠",
            Rel::Lt => "<",
            Rel::Le => "≤",
            Rel::Gt => ">",
            Rel::Ge => "≥",
            Rel::Approx => "≈",
        }
    }
}

/// 関係 1 つ（鎖 `a = b = c` は関係 2 つ）
struct Link {
    /// 何番目の項目（カンマで区切った鎖）か
    item: usize,
    /// その鎖の何番目の関係か
    k: usize,
    rel: Rel,
    /// 展開した両辺
    l: Expr,
    r: Expr,
    /// 展開する前の両辺の、f64 に収まらない数を書いてある桁に戻したもの（厳密の比べに使う。どの桁か分からなければ None）
    exact: Option<[Expr; 2]>,
    /// 展開した両辺に、数値で求めた積分・極限・無限和の値が入っているか
    numeric: bool,
    /// 展開した両辺に入っている、標本からの値の印（[`doubt`]）
    doubts: [Vec<doubt::Doubt>; 2],
    /// 書いた両辺（計算エンジンの文字。≈ の許す差と「恒等式: …」の文）
    l_text: String,
    r_text: String,
    /// 展開する前の両辺の名前（Σ の上限など、展開で数に畳まれるパラメータも「（n = 3 のとき）」に出すため）
    names: Vec<String>,
}

/// 関係の判定
enum Kind {
    /// 座標を使わない関係
    Constant,
    /// 座標を使う恒等式
    Identity,
    /// 座標を使う、恒等式でない等式
    Other,
}

/// 「≈ は定数どうし」の誤り（座標を使う行の ≈）
const APPROX_ONLY: &str = "≈ は、座標を使わない値どうしの比べ（π ≈ 3.14 など）にだけ使えます";

/// 行の頭の名前のうち、その名前の道が読む行（主張の行として読まない）
const LINE_HEADS: &[&str] = &[
    "fourier", "cobweb", "orbit", "orbitpoints", "escape", "newton", "iterate", "converge", "ifs", "recurrence", "bifurcation", "apollonius", "menger",
    "mandelbulb", "weierstrass", "conformal", "linear", "epicycles", "locus", "envelope", "surface", "surfacetext", "tube", "lk", "hline", "hseg",
    "hpolygon", "hcircle", "tiling", "crit", "orient", "lsystem", "arrow",
];

/// 値の範囲だけで空と決まる集合か
pub(crate) fn is_vacant(s: &crate::parser::SetE, dim: usize, params: &Params) -> bool {
    points::Members::vacant(s, dim, params)
}

/// 主張の行なら、その結果（定数の関係は図形なしで種類に真偽、恒等式の並びは定義される所の塗り）。主張の行でなければ None
pub(crate) fn claim_row(source: &str, params: &Params, space: &Space) -> Option<Result<Plot, String>> {
    let before = crate::expand::notes();
    let found = read_claim(source, params, space);
    // 範囲の開いた最小・最大のある行が主張でなければ、ここで値を試した注意（描いているのは下限、など）は残さない。
    // その行は、この後の論理式の道が ∃・∀ で読み直す（文書 26 の SN13）
    if found.is_none() && crate::expand::extremum::outside_heads(source) != source {
        crate::expand::clear_notes();
        before.iter().for_each(|n| crate::expand::add_note(n));
    }
    found
}

/// 要素の数の等式 `abs(⦃1,2,3⦄)=3`・`{count}(⦃1,2⦄)=2` で、集合が有限と分からないときの誤り（文書 33 の TI13）。当てはまらない行は None
pub(crate) fn size_refusal(source: &str) -> Option<String> {
    // 個数を値に持つ関数の定義の行 c(n) = |{k ∈ ℕ ∣ k² ≤ n}|（n は引数）は、比べる等式ではない
    if counting_definition(source).is_some() {
        return None;
    }
    uncounted(source)
}

/// [`size_refusal`] の、定義の行 $p(b)=\#\{\dots\}$ も受けるもの（個数の決まらない集合が、等式・不等式の中にあるか）
pub(crate) fn uncounted(source: &str) -> Option<String> {
    if !source.contains("abs(") && !source.contains("{count}") {
        return None;
    }

    // 座標の入った行 y = |{t ∈ A ∣ t > x}| は、グラフ
    let rest = outside(source);
    if !rest.contains(['=', '<', '>', '≠', '≤', '≥']) || rest.contains(['x', 'y', 'z']) {
        return None;
    }
    sized_groups(source).into_iter().find(|g| (g.contains(|c| crate::parser::LOGIC_CHARS.contains(c)) || g.starts_with('[')) && is_finite_set(g) == Some(false)).map(|g| {
        // 長い条件は、計算エンジンの文のままでは読みにくい
        let name = if g.chars().count() <= 6 { g } else { "この集合".into() };
        format!("{name} は有限集合と分からないので、要素の数を比べられません（長さ・面積なら λ(A) の形で書いてください）")
    })
}

/// 集合の個数・大きさを値に持つ関数の定義の行 $c(n)=\lvert\{k\in\mathbb N\mid k^2\le n\}\rvert$ なら、その名前。
/// 引数の値が決まるまで数えられないので、図は描けないことがある
pub(crate) fn counting_definition(source: &str) -> Option<String> {
    let right = source.split_once('=')?.1;
    let sized = sized_groups(right).iter().any(|g| g.contains(|c| crate::parser::LOGIC_CHARS.contains(c)));
    waiting_definition(source).filter(|_| sized)
}

/// 引数のある定義の行 $w(u,v)=\sum_{F(x,y)=(u,v)}\cdots$ の名前（引数に数を入れてから値の決まるものの説明に）
pub(crate) fn waiting_definition(source: &str) -> Option<String> {
    let (name, args) = crate::parser::definition_head(source)?;
    let own = !args.is_empty() && args.iter().all(|a| !crate::expand::is_slider(a) && !crate::expand::is_defined(a));
    (own && crate::expand::is_defined(&name)).then_some(name)
}

/// 括弧の外の文字だけの文
fn outside(text: &str) -> String {
    let mut depth = 0;
    text.chars()
        .filter(|c| {
            depth += i32::from("([{⟦⦃".contains(*c));
            let out = depth == 0;
            depth -= i32::from(")]}⟧⦄".contains(*c));
            out
        })
        .collect()
}

/// 大きさの記号 `abs(…)`・`{count}(…)` の、括弧の中身
fn sized_groups(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for head in ["abs(", "{count}"] {
        for (k, _) in text.match_indices(head) {
            let rest = text[k + head.len()..].trim_start();
            let rest = if head.ends_with('(') { rest } else if let Some(r) = rest.strip_prefix('(') { r } else { continue };
            let mut depth = 1;
            let end = rest.char_indices().find_map(|(i, c)| {
                depth += match c {
                    '(' | '[' | '{' | '⟦' | '⦃' => 1,
                    ')' | ']' | '}' | '⟧' | '⦄' => -1,
                    _ => 0,
                };
                (depth == 0).then_some(i)
            });
            out.extend(end.map(|i| rest[..i].trim().to_string()));
        }
    }
    out
}

/// 集合の文なら、有限集合と分かるか
fn is_finite_set(text: &str) -> Option<bool> {
    let set = crate::parser::parse_set(text, &crate::expand::names()).ok()?;
    // 点を並べられない大きさの $\{0,1\}^n$ と、その部分集合は、並べずに数えられれば有限
    let counted = || crate::views::product_sets::whole_product(&set).is_some() || matches!(crate::views::product_sets::count(&set), Some(Ok(n)) if n.is_finite());
    Some(crate::views::set_size::elements(&set, &crate::expand::sliders()).is_some() || counted())
}

/// 上限・下限・最大・最小の引数の集合 `@supof(⦃…⦄)`・`max ⦃…⦄` と、要素の数 `abs(⦃…⦄)`（有限集合だけ）を除いた文
fn without_order_sets(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::new();
    let mut k = 0;
    while k < chars.len() {
        let head = out.trim_end();
        let set = match chars[k] {
            '(' if head.ends_with("abs") || head.ends_with("{count}") => {
                let inside = sized_groups(&format!("abs{}", chars[k..].iter().collect::<String>())).into_iter().next().unwrap_or_default();
                inside.contains(|c| crate::parser::LOGIC_CHARS.contains(c)) && is_finite_set(&inside) == Some(true)
            }
            // 積分の範囲の中の記号 `@intset((x,y),(x,y)∈∂(D); …)` も数えない（文書 36 の RG2。∫_D dω = ∮_{∂D} ω）
            // Σ・Π の番号の条件 `@sumset(z; z∈⦃1,i,-1,-i⦄)` も（文書 44）
            // 選んだ元の最大・最小の集合 `@choicemax(j∈I_2) s_(j)=1` も
            '(' => ["@intset", "@sumset", "@prodset", "@choicemax", "@choicemin", "@choicesup", "@choiceinf"].iter().any(|n| head.ends_with(n)) || crate::parser::ORDER_VALUES.iter().any(|n| head.ends_with(&format!("@{n}"))),
            '⦃' => head.ends_with("max") || head.ends_with("min"),
            _ => false,
        };
        if !set {
            out.push(chars[k]);
            k += 1;
            continue;
        }
        let mut depth = 0;
        while k < chars.len() {
            depth += match chars[k] {
                '(' | '[' | '{' | '⟦' | '⦃' => 1,
                ')' | ']' | '}' | '⟧' | '⦄' => -1,
                _ => 0,
            };
            k += 1;
            if depth == 0 {
                break;
            }
        }
    }
    out
}

/// `@cases(…)` の括弧の中を除いた文
fn without_cases(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(at) = rest.find("@cases(") {
        let open = at + "@cases".len();
        let mut depth = 0i32;
        let end = rest[open..].char_indices().find_map(|(k, c)| {
            match c {
                '(' => depth += 1,
                ')' => depth -= 1,
                _ => {}
            }
            (depth == 0).then_some(open + k)
        });
        let Some(end) = end else { break };
        out += &rest[..=open];
        rest = &rest[end..];
    }
    out + rest
}

/// 2 次形式 `{vec_x}^(T)A{vec_x}`（左右の x は座標の組。決めた列ベクトルが 1 回だけ出る x^T G y・Ax=b は、ふつうの主張）か
fn form_of_x(source: &str) -> bool {
    source.contains("vec_x") && !(source.matches("vec_x").count() == 1 && crate::expand::is_defined("vec_x"))
}

fn read_claim(source: &str, params: &Params, space: &Space) -> Option<Result<Plot, String>> {
    let chars: Vec<char> = source.chars().collect();
    if !chars.iter().any(|c| "=＝<＜>＞≤≥≦≧≈≒≠".contains(*c)) {
        return None;
    }
    // 論理・集合の記号（≠ のほか）のある行は論理式の道。2 次形式・± は今の道
    // （最小・最大の範囲 `@min(t∈(0,1))` の ∈ は数えない。文書 26 の SN13）
    // 上限・最大の引数の中の記号 `@supof(⦃…⦄)=1` も数えない（文書 33 の TI11）
    // 場合分けの条件の中の記号（定義域を付けた関数の値 f(1,1,0) = 1）も数えない
    if without_cases(&without_order_sets(&crate::expand::extremum::outside_heads(source))).chars().any(|c| c != '≠' && crate::parser::LOGIC_CHARS.contains(c)) && !crate::equation::direct_sum_row(source) && !crate::views::measure::value_row(source) || form_of_x(source) || chars.iter().any(|&c| c == '±' || c == '∓') {
        return None;
    }
    let head = source.trim_start().strip_prefix('@').map(|s| s.chars().take_while(|c| c.is_ascii_alphanumeric()).collect::<String>());
    if head.is_some_and(|h| LINE_HEADS.contains(&h.as_str())) {
        return None;
    }
    // 括弧の外の ≈・≒・≠ を = にして読む（どの関係だったかは、元の文字で見る）。括弧の中（Σ の条件など）はそのまま
    let mut depth = 0i32;
    let mut approx = false;
    let text: String = chars
        .iter()
        .map(|&c| {
            match c {
                '(' | '[' | '{' | '⟦' => depth += 1,
                ')' | ']' | '}' | '⟧' => depth -= 1,
                '≈' | '≒' if depth == 0 => {
                    approx = true;
                    return '=';
                }
                '≠' if depth == 0 => return '=',
                _ => {}
            }
            c
        })
        .collect();
    let not_claim = || approx.then(|| Err(APPROX_ONLY.to_string()));
    let Ok(mut chains) = crate::parser::parse_system_with(&text, &crate::expand::names()) else { return not_claim() };
    for c in &mut chains {
        c.exprs = crate::expand::extremum::by_bounds(std::mem::take(&mut c.exprs), &c.rels);
    }
    let spans = expr_spans(&chars, &chains);
    let mut links = Vec::new();
    let mut bare = Vec::new();
    for (i, chain) in chains.iter_mut().enumerate() {
        if chain.exprs.iter().any(|e| !claim_shape(e)) {
            return not_claim();
        }
        if chain.rels.is_empty() {
            bare.push(i);
            continue;
        }
        // 定義の行（左辺が 1 つの名前・数列の項・定義した関数の頭）は主張ではない。= でない a_5 < 33・a ≤ 3 は、決まった値の主張
        let defines = !matches!((chain.rels[0], chars.get(rel_position(&chars, chain.pos[0], chain.pos[1]))), (crate::parser::Rel::Lt | crate::parser::Rel::Le | crate::parser::Rel::Gt | crate::parser::Rel::Ge, _) | (_, Some('≠')));
        // 番号と範囲で決めた族の値 T_{1,2,3} = 1 は、決まった値の主張
        let item = defines.then(|| crate::views::index_rows::settled_item(&chain.exprs[0], params)).flatten();
        if let Some(item) = item {
            chain.exprs[0] = item;
        } else if defines && is_definition(&chain.exprs[0]) {
            return not_claim();
        }
        for (k, rel) in chain.rels.iter().enumerate() {
            let at = rel_position(&chars, chain.pos[k], chain.pos[k + 1]);
            let rel = match (chars.get(at), rel) {
                (Some('≈' | '≒'), _) => Rel::Approx,
                (Some('≠'), _) => Rel::Ne,
                (_, crate::parser::Rel::Eq) => Rel::Eq,
                (_, crate::parser::Rel::Lt) => Rel::Lt,
                (_, crate::parser::Rel::Le) => Rel::Le,
                (_, crate::parser::Rel::Gt) => Rel::Gt,
                (_, crate::parser::Rel::Ge) => Rel::Ge,
            };
            let mut doubts = [Vec::new(), Vec::new()];
            let (pair, numeric) = crate::expand::numeric_in(|| {
                let mut side = |j: usize| {
                    let (e, d) = doubt::within(|| crate::expand::expand(&chain.exprs[k + j], params).ok());
                    doubts[j] = d;
                    e
                };
                Some([side(0)?, side(1)?])
            });
            let Some([l, r]) = pair else { return not_claim() };
            if !claim_shape(&l) || !claim_shape(&r) {
                return not_claim();
            }
            let piece = |(a, b): (usize, usize)| chars[a..b].iter().collect::<String>();
            let mut names = Vec::new();
            chain.exprs[k].collect_vars(&mut names);
            chain.exprs[k + 1].collect_vars(&mut names);
            // f(x) = a x の a のように、定義の中のスライダーも
            chain.exprs[k..k + 2].iter().for_each(|e| names.extend(crate::expand::reached_in(e, params)));
            let (l_text, r_text) = (piece(spans[i][k]), piece(spans[i][k + 1]));
            // 座標の名前の関数 x(r, θ) は右辺の式に、大きさを書かない単位行列は行列に替えて（[`crate::exact::convert_source`] と同じ）
            let written = |text: &str, e: &Expr| {
                let e = crate::judge::with_digits(text, e)?;
                let e = crate::views::coordinate_functions::opened(&e).unwrap_or(e);
                Some(crate::views::matrix_rows::opened(&e, params).unwrap_or(e))
            };
            let exact = written(&l_text, &chain.exprs[k]).zip(written(&r_text, &chain.exprs[k + 1])).map(|(l, r)| [l, r]);
            links.push(Link { item: i, k, rel, l, r, exact, numeric, doubts, l_text, r_text, names });
        }
    }
    if links.is_empty() {
        return not_claim();
    }
    // 座標を使う関係を分ける。座標を使う関係が 1 つだけの行・座標を使う不等式は、今の道（陰関数・領域）
    let coordinate = |l: &Link| uses_coordinates(&l.l, params, space) || uses_coordinates(&l.r, params, space);
    let uses: Vec<bool> = links.iter().map(coordinate).collect();
    if uses.iter().any(|&u| u) && (links.len() == 1 || links.iter().zip(&uses).any(|(l, &u)| u && l.rel != Rel::Eq)) {
        return not_claim();
    }
    let mut kinds = Vec::with_capacity(links.len());
    for (link, &u) in links.iter().zip(&uses) {
        kinds.push(if !u {
            Kind::Constant
        } else {
            match identity(&link.l, &link.r, params, space) {
                Some(true) => Kind::Identity,
                Some(false) => Kind::Other,
                // 計算できない（決めていない名前など）: 今の道が誤りを出す
                None => return not_claim(),
            }
        });
    }
    let identities: Vec<usize> = (0..links.len()).filter(|&k| matches!(kinds[k], Kind::Identity)).collect();
    if kinds.iter().any(|k| matches!(k, Kind::Other)) {
        // ≈・≠ は、残りを今の道に渡すと = になるので、恒等式を除く読み方をしない
        if identities.is_empty() || links.iter().any(|l| matches!(l.rel, Rel::Approx | Rel::Ne)) {
            return not_claim();
        }
        // 恒等式の関係だけを除いて、残りを今の道で描く
        let shown: Vec<String> = identities.iter().map(|&k| format!("{} = {}", links[k].l_text, links[k].r_text)).collect();
        let rest = without_links(&chains, &links, &identities);
        return Some((|| {
            let mut rest = rest;
            crate::equation::expand_chains(&mut rest, params)?;
            let plot = crate::equation::compile_chains(rest, params, space)?;
            crate::expand::add_note(&format!("恒等式: {}", subscripts(&shown.join("、"))));
            Ok(plot)
        })());
    }
    Some(judge(&links, &kinds, &bare, chains.len(), params, space))
}

/// 座標を使う関係の無い行（定数の関係と恒等式だけ）の判定
fn judge(links: &[Link], kinds: &[Kind], bare: &[usize], items: usize, params: &Params, space: &Space) -> Result<Plot, String> {
    // 定数の関係の値。決めていない名前は、行の全部の名前の誤り（「a, b のスライダーを追加」）
    let constants: Vec<&Link> = links.iter().zip(kinds).filter(|(_, k)| matches!(k, Kind::Constant)).map(|(l, _)| l).collect();
    let mut used: Vec<String> = Vec::new();
    for n in constants.iter().flat_map(|l| &l.names) {
        if params.contains_key(n) && !used.contains(n) {
            used.push(n.clone());
        }
    }
    let mut values = Vec::with_capacity(constants.len());
    for link in &constants {
        let mut pair = [C::new(0.0, 0.0); 2];
        // 片側に i を書いた等式 √(−3) = √3 i は、複素数の等式。もう片側の途中の値が実数でなくても、複素数として計算する
        let complex = [&link.l, &link.r].iter().any(|e| crate::parser::uses_i(e) || params.iter().any(|(n, v)| v.im != 0.0 && e.uses_var(n)));
        for (side, e) in [&link.l, &link.r].into_iter().enumerate() {
            let prog = match Program::compile_with(e, &[], params) {
                Ok(p) => p,
                Err(err) => {
                    let all = Expr::list(constants.iter().flat_map(|l| [l.l.clone(), l.r.clone()]).collect());
                    return Err(crate::eval::param_error_in(&all, &[], params).unwrap_or_else(|| crate::eval::param_error(err.clone(), || err)));
                }
            };
            for p in prog.used_params() {
                if !used.contains(p) {
                    used.push(p.clone());
                }
            }
            let mut out = [C::new(0.0, 0.0)];
            prog.eval_batch(&[], &mut out);
            if complex && out[0].re.is_nan() && !crate::parser::uses_i(e) {
                let zero = Expr::Bin(BinOp::Mul, Box::new(Expr::Num(0.0)), Box::new(Expr::Const(crate::parser::Constant::I)));
                if let Ok(p) = Program::compile_with(&Expr::Bin(BinOp::Add, Box::new(e.clone()), Box::new(zero)), &[], params) {
                    p.eval_batch(&[], &mut out);
                }
            }
            // 打ち消し合って f64 の桁が足りない側（$\sum_k(-1)^k\binom{100}{k}2^{-k}$）は、分数で計算した値で
            let text = if side == 0 { &link.l_text } else { &link.r_text };
            pair[side] = match crate::value::mended(e, text, params) {
                Some(Expr::Num(v)) => C::new(v, 0.0),
                _ => out[0],
            };
        }
        values.push(pair);
    }
    let total = links.len();
    let place = |link: &Link| {
        let n = links.iter().position(|l| std::ptr::eq(l, link)).unwrap_or(0) + 1;
        if total == 1 {
            format!("{} ", link.rel.symbol())
        } else {
            format!("{n} つ目の {} ", link.rel.symbol())
        }
    };
    // 答えには式が残らないので、行列式の中で数に畳まれたスライダーも、使ったと数える（|det N| = 1 が、動かしても前の値のまま残っていた）
    crate::expand::note_params(&used);
    // 積分の範囲・集合の中など、展開の途中で値を使ったスライダーも書く（∮_{∂D} の D の a）
    let mut told = used.clone();
    crate::expand::used_params().into_iter().for_each(|n| if !told.contains(&n) { told.push(n) });
    let when = when_text(&told, params);
    // どの等号・不等号も、数値の比べを使わずに決めたか
    let mut proven = true;
    for (&link, [a, b]) in constants.iter().zip(&values) {
        let tol = link.approx_tolerance();
        // 差が丸めの許し（10⁻⁹）の中なら、厳密の道で差の符号を決め直す（6004799503160661/2⁵⁴ は 1/3 と同じ f64 だが、等しくない）
        // 式で書いたスライダー a = √2 は、その式の値で
        // 小数のスライダーは、短い小数なら書いた桁のとおり（丸めた数 1.4142135623730951 では、等しいとも違うとも言えない）
        let whole = used.iter().all(|n| params.get(n).is_some_and(|v| !crate::belongs::is_rounded(v.im) && !crate::belongs::is_rounded(v.re)) || by_formula(n, params));
        let exact = if whole { exact_order(link, &used, params, *a, *b).or_else(|| by_fractions(link, params, *a, *b)) } else { steady(link, &used, params, *a, *b) };
        // 1 のべき根の和 Σe^{2πik/n}・cos(2π/7)+… は、円分多項式で割った余りで（検算 qa9）
        let exact = exact.or_else(|| if link.rel != Rel::Approx && !link.numeric && whole && near(*a, *b) { by_unit_roots(link, params) } else { None });
        // 丸めの幅が、等しいとみなす許しより広い側があるか（値そのものが丸めの残りかもしれない）
        let finite = [a.re, a.im, b.re, b.im].iter().all(|v| v.is_finite());
        let blurred = || [&link.l, &link.r].iter().any(|e| crate::value::rounding_width(e, params) > 1e-9 * (1.0 + a.norm().max(b.norm())));
        // 打ち消し合って桁の足りない側があるか。√(x−a)+√(a−x) の x = a のように、分数のままなら決まるものは、それで決める
        let starved = exact.is_none()
            && link.rel != Rel::Approx
            && a.re.is_finite()
            && b.re.is_finite()
            && [(&link.l, &link.l_text), (&link.r, &link.r_text)].iter().any(|(e, t)| crate::value::short_of_digits(e, params) && crate::value::mended(e, t, params).is_none())
            && blurred();
        let exact = exact.or_else(|| if starved { by_terms(link, &used, params, *a, *b) } else { None });
        // 途中の値が f64 に収まらない側（$\frac1{\cosh^2a}$ の a = 1000）: 厳密の道か、スライダーの字のままの恒等式で
        let beyond = exact.is_none() && !finite && !speaks_of_infinity(&link.l) && !speaks_of_infinity(&link.r) && [&link.l, &link.r].iter().any(|e| crate::belongs::overflows(e, params));
        let exact = exact.or_else(|| if beyond && whole { beyond_range(link, &used, params) } else { None });
        let exact = exact.or_else(|| if whole { by_values(link, params, *a, *b) } else { None });
        // 標本からの値の入った側は、差が大きく見えても、書いた式のまま計算し直す
        let doubted = link.rel != Rel::Approx && link.doubts.iter().any(|d| !d.is_empty());
        let exact = exact.or_else(|| if doubted && whole { as_written(link, params) } else { None });
        proven &= exact.is_some();
        let verdict = match &exact {
            Some((order, _)) => Ok(link.rel.accepts(*order)),
            None if beyond => {
                crate::expand::set_kind(format!("真か偽か、値が大きすぎて決められません{when}"));
                return Ok(Plot::Multi(Vec::new()));
            }
            // f64 に収まらなかった値どうしは、同じ ∞ でも等しいとは言えない
            None if a.re.is_infinite() && a.re == b.re && !speaks_of_infinity(&link.l) && !speaks_of_infinity(&link.r) => {
                crate::expand::set_kind(format!("真か偽か、値が大きすぎて決められません{when}"));
                return Ok(Plot::Multi(Vec::new()));
            }
            // 差が小さいだけでは、等しいとも、どちらが大きいとも言えない（厳密の道で決まらなかった 2⁻⁶⁴ と 0）
            None if link.rel != Rel::Approx && finite && near(*a, *b) => {
                crate::expand::set_kind(if total == 1 {
                    format!("真か偽か、数値では決められません（左右の差は 10⁻⁹ より小さい。等しいかは確かめていません）{when}")
                } else {
                    format!("真か偽か、数値では決められません（{}の左右の差は 10⁻⁹ より小さい。等しいかは確かめていません）{when}", place(link))
                });
                return Ok(Plot::Multi(Vec::new()));
            }
            // 標本の平均から作った値（その微分なども）は、違って見えても、標本のぶれかもしれない
            None if link.rel != Rel::Approx && crate::expand::noted(&|n| n.starts_with("点ごとに標本")) => {
                crate::expand::set_kind(format!("真か偽か、標本からの値が入っているので決められません{when}"));
                return Ok(Plot::Multi(Vec::new()));
            }
            // 探した最大・最小は片側だけ確か、見積もった極限はどちら側も確かでない
            None if doubted && a.im == 0.0 && b.im == 0.0 && !a.re.is_nan() && !b.re.is_nan() => {
                let written = |j: usize| link.exact.as_ref().map(|e| &e[j]);
                let found = doubt::decide(link.rel, [a.re, b.re], [&link.doubts[0], &link.doubts[1]], [written(0), written(1)]);
                // 値から決まらなければ、値を使わない定理・文の判定で
                match found.or_else(|why| written(0).zip(written(1)).and_then(|(l, r)| proofs::verdict(link.rel, [l, r], [a.re, b.re], params)).ok_or(why)) {
                    Ok(t) => Ok(t),
                    Err(why) => {
                        crate::expand::set_kind(format!("真か偽か、{why}ので決められません{when}"));
                        return Ok(Plot::Multi(Vec::new()));
                    }
                }
            }
            // 等分した点での最大・最小は、間の細い山を落とす。極限の中では、いくらでもずれる
            None if link.rel != Rel::Approx && crate::expand::noted(&|n| n == crate::expand::SAMPLED_EXTREMUM) => {
                crate::expand::set_kind(format!("真か偽か、最大・最小が近似の値なので決められません{when}"));
                return Ok(Plot::Multi(Vec::new()));
            }
            // 数値で求めた積分・和の誤差かもしれない細かい差（なぞった縁の検算は相対 10⁻⁵ まで、$\int_0^1\lvert\sin10^4\pi x\rvert dx$ は 3·10⁻⁸ ずれる）
            None if link.estimated() && link.rel != Rel::Approx && !near(*a, *b) && nearly(*a, *b) && (link.on_surface() || link.rough() || crate::expand::noted(&|n| n.starts_with("変数の端の積分は近似"))) => {
                crate::expand::set_kind(format!("真か偽か、数値では決められません（{}の左右の差は、誤差の見積もりより小さい）{when}", place(link)));
                return Ok(Plot::Multi(Vec::new()));
            }
            None if starved => {
                crate::expand::set_kind(format!("真か偽か、数値では決められません（打ち消し合いが大きく、計算の桁が足りません）{when}"));
                return Ok(Plot::Multi(Vec::new()));
            }
            None => holds(link.rel, *a, *b, tol),
        };
        match verdict {
            Ok(true) => {}
            Ok(false) => {
                let gap = exact.and_then(|(_, gap)| gap).filter(|d| d.is_finite() && *d != 0.0);
                // 厳密な差と合わない値（数値で求めた極限の 14 桁目のずれ）は、数で書いた辺と差から求め直す
                let number = |j: usize| {
                    let text = if j == 0 { &link.l_text } else { &link.r_text };
                    text.chars().any(|c| c.is_ascii_digit()) && text.chars().all(|c| c.is_ascii_digit() || matches!(c, '.' | '-' | ' ' | '(' | ')'))
                };
                let (mut a, mut b) = (*a, *b);
                if let Some(d) = gap.filter(|d| a.im == 0.0 && b.im == 0.0 && (a.re - b.re - d).abs() > 1e-15 * (a.re.abs() + b.re.abs())) {
                    if number(1) {
                        a.re = b.re + d;
                    } else if number(0) {
                        b.re = a.re - d;
                    }
                }
                // 数値で見積もった極限・積分の細かいずれ（0 を 2.2·10⁻¹³ と書く）は、式の計算の値があればそちらで
                let precise = |v: C, j: usize| {
                    let exact = || crate::complex_rows::number(&crate::exact::term_in(&link.exact.as_ref()?[j], params, &[])?).filter(|w| (w - v).norm() <= 1e-6 * (1.0 + v.norm()));
                    if link.estimated() { exact().unwrap_or(v) } else { v }
                };
                let (a, b) = (&precise(a, 0), &precise(b, 1));
                let (ta, tb) = pair_text(*a, *b);
                let gap = gap.map_or(String::new(), |d| format!("、差 {}", tiny_text(d)));
                let allowed = if link.rel == Rel::Approx { format!("、許す差 {}", short(tol.unwrap_or(1e-3 * a.norm().max(b.norm())))) } else { String::new() };
                // 丸めた値を = で書いた行（π = 3.14159…）
                let hint = if link.rel == Rel::Eq && link.has_decimals() && near(*a, *b) { "。丸めた値なら ≈ で" } else { "" };
                let values = if beyond { "（途中の値が大きすぎるので、式のまま比べました）".to_string() } else { format!("（左 {ta}、右 {tb}{gap}{allowed}{hint}）") };
                crate::expand::set_kind(if total == 1 {
                    format!("成り立たない（偽）{values}{when}")
                } else {
                    format!("成り立たない（偽）: {}が成り立ちません{values}{when}", place(link))
                });
                return Ok(Plot::Multi(Vec::new()));
            }
            Err(side) => {
                let side = if side == 0 { "左" } else { "右" };
                return Err(if total == 1 {
                    format!("{side}の値が実数になりません（極限が無い・定義されない所など）")
                } else {
                    format!("{}の{side}の値が実数になりません（極限が無い・定義されない所など）", place(link).trim_end())
                });
            }
        }
    }
    let rest = if bare.is_empty() || items < 2 {
        String::new()
    } else {
        format!("（{} つ目は式だけ）", bare.iter().map(|i| (i + 1).to_string()).collect::<Vec<_>>().join("・"))
    };
    let ids: Vec<&Link> = links.iter().zip(kinds).filter(|(_, k)| matches!(k, Kind::Identity)).map(|(l, _)| l).collect();
    if ids.is_empty() {
        if proven {
            crate::expand::forget_note(ROUGH);
        }
        crate::expand::set_kind(format!("成り立つ（真）{when}{rest}"));
        return Ok(Plot::Multi(Vec::new()));
    }
    // 恒等式の並び（D8）: 両辺が実数で定義される所の共通部分を塗る。3D 表示では塗らない（立体で箱を埋めて、ほかの図形を隠すため）
    if !flat_view() {
        crate::expand::set_kind(format!("恒等式（定義される所の全体。塗るのは 2D 表示だけ）{rest}"));
        return Ok(Plot::Multi(Vec::new()));
    }
    let f = ids.iter().map(|l| domain_marker(&l.l, &l.r)).reduce(|a, b| Expr::Bin(BinOp::Add, Box::new(a), Box::new(b))).unwrap_or(Expr::Num(0.0));
    let chain = Chain { exprs: vec![f, Expr::Num(0.0)], rels: vec![crate::parser::Rel::Eq], pos: vec![0, 0] };
    let plot = crate::equation::compile_chains(vec![chain], params, space)?;
    crate::expand::set_kind(format!("陰関数（恒等式: 定義される所の全体）{rest}"));
    Ok(plot)
}

impl Link {
    /// 数値で求めた値の誤差が、目標より大きいかもしれないか: 見積もりが届かなかった注があるか、細かく動く・狭い所で変わる式
    fn rough(&self) -> bool {
        crate::expand::noted(&|n| n.starts_with(ROUGH) || TRACED.iter().any(|t| n.starts_with(t)) || n.starts_with(crate::discrete::fractional::EXTRAPOLATED))
            || self.exact.iter().flatten().any(doubt::fine)
    }

    /// 小数を書いているか
    fn has_decimals(&self) -> bool {
        [&self.l_text, &self.r_text].iter().any(|t| !decimals(t).is_empty())
    }

    /// `sides` の小数が全部、行に書いた小数か。展開で数になった積分などの値は、丸めが入っているので、桁のとおりの数とは読めない
    fn only_written_decimals(&self, sides: [&Expr; 2]) -> bool {
        let written: Vec<f64> = [&self.l_text, &self.r_text].iter().flat_map(|t| decimals(t)).map(|d| d.1).collect();
        let found = std::cell::Cell::new(true);
        for e in sides {
            e.rewrite(&|x| {
                if let Expr::Num(v) = x {
                    found.set(found.get() && (v.fract() == 0.0 || v.is_infinite() || written.contains(&v.abs())));
                }
                None
            });
        }
        found.get()
    }

    /// 数値で求めた値（領域の上の積分は、展開が数にしている）が入っているか
    fn estimated(&self) -> bool {
        let found = std::cell::Cell::new(self.numeric);
        self.exact.iter().flatten().for_each(|e| {
            e.rewrite(&|x| {
                found.set(found.get() || matches!(x, Expr::Op { op, .. } if op == "intset"));
                None
            });
        });
        found.get()
    }

    /// 境界・縁・面の上の積分が書いてあるか
    fn on_surface(&self) -> bool {
        [&self.l_text, &self.r_text].iter().any(|t| t.contains("@intset(") && (t.contains("∈∂") || t.contains("{d_S}")))
    }

    /// ≈ の許す差（D9）: 両辺に書いた小数の、最後の桁の半分の大きいほう。小数が無ければ None（相対 10⁻³）
    fn approx_tolerance(&self) -> Option<f64> {
        if self.rel != Rel::Approx {
            return None;
        }
        [&self.l_text, &self.r_text].iter().flat_map(|t| decimals(t)).map(|d| 0.5 * 10f64.powi(-(d.0 as i32))).reduce(f64::max)
    }
}

/// 文字の中の小数 `3.14` の、小数点より下の桁の数と値（名前の一部の数字は数えない）
fn decimals(text: &str) -> Vec<(usize, f64)> {
    let cs: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < cs.len() {
        let starts = cs[i].is_ascii_digit() && (i == 0 || !(cs[i - 1].is_alphanumeric() || cs[i - 1] == '_' || cs[i - 1] == '.'));
        if !starts {
            i += 1;
            continue;
        }
        let from = i;
        while i < cs.len() && cs[i].is_ascii_digit() {
            i += 1;
        }
        if i + 1 < cs.len() && cs[i] == '.' && cs[i + 1].is_ascii_digit() {
            let s = i + 1;
            i = s;
            while i < cs.len() && cs[i].is_ascii_digit() {
                i += 1;
            }
            out.push((i - s, cs[from..i].iter().collect::<String>().parse().unwrap_or(f64::NAN)));
        }
    }
    out
}

/// 関係が成り立つか。値が数でない（実数でない・定義されない）なら Err（0 なら左、1 なら右）
fn holds(rel: Rel, a: C, b: C, approx: Option<f64>) -> Result<bool, usize> {
    // ±∞ は実数の側に数える（極限の値）
    let real = |z: C| -> Option<f64> {
        if z.re.is_nan() || z.im.is_nan() {
            return None;
        }
        if z.re.is_infinite() {
            return (z.im == 0.0).then_some(z.re);
        }
        let v = crate::eval::as_real(z);
        v.is_finite().then_some(v)
    };
    let finite = |z: C| z.re.is_finite() && z.im.is_finite();
    let (ra, rb) = (real(a), real(b));
    let scale = a.norm().max(b.norm());
    let base = 1e-9 * (1.0 + scale);
    let close = |d: f64| match rel {
        Rel::Approx => d <= base + approx.unwrap_or(1e-3 * scale) * (1.0 + 1e-12),
        _ => d <= base,
    };
    match rel {
        Rel::Eq | Rel::Ne | Rel::Approx => {
            let same = match (ra, rb) {
                (Some(x), Some(y)) if x.is_infinite() || y.is_infinite() => x == y,
                (Some(x), Some(y)) => close((x - y).abs()),
                // 複素数の値どうしは複素数で比べる（e^{iπ} = −1 など）
                _ if finite(a) && finite(b) => close((a - b).norm()),
                _ => return Err(if ra.is_none() && !finite(a) { 0 } else { 1 }),
            };
            Ok(if rel == Rel::Ne { !same } else { same })
        }
        Rel::Lt | Rel::Le | Rel::Gt | Rel::Ge => {
            let x = ra.ok_or(0usize)?;
            let y = rb.ok_or(1usize)?;
            let (x, y) = if matches!(rel, Rel::Gt | Rel::Ge) { (y, x) } else { (x, y) };
            Ok(if x.is_infinite() || y.is_infinite() {
                if rel == Rel::Lt || rel == Rel::Gt {
                    x < y
                } else {
                    x <= y
                }
            } else if rel == Rel::Lt || rel == Rel::Gt {
                x < y - base
            } else {
                x <= y + base
            })
        }
    }
}

/// 値の範囲だけで空と決まる集合か（平方の和 = 負の数など。決まらなければ偽）
pub(crate) fn vacant(s: &crate::parser::SetE, params: &Params) -> bool {
    let dim = crate::logic::arity(s, &crate::expand::set_def).unwrap_or(0);
    (1..=10).contains(&dim) && points::Members::vacant(s, dim, params)
}

/// 「（n = 3 のとき）」（使ったパラメータの値。無ければ空）
pub(crate) fn when_text(used: &[String], params: &Params) -> String {
    let parts: Vec<String> = used.iter().filter_map(|n| params.get(n).map(|v| format!("{} = {}", crate::expand::screen_name(n), value_text(*v, 6)))).collect();
    if parts.is_empty() {
        String::new()
    } else {
        format!("（{} のとき）", parts.join("、"))
    }
}

/// 近い 2 つの値 `a`・`b` の、違いの見える桁までの文。丸めた値を = で書いたとみられる近さなら ≈ の案内も
pub(crate) fn close_pair(a: f64, b: f64) -> Option<String> {
    let far = (a - b).abs() / (1.0 + a.abs().max(b.abs()));
    if a == b || far.is_nan() || far > 1e-3 {
        return None;
    }
    let (ta, tb) = pair_text(C::new(a, 0.0), C::new(b, 0.0));
    Some(format!("左 {ta}、右 {tb}{}", if far <= 1e-9 { "。丸めた値なら ≈ で" } else { "" }))
}

/// 左右の値の文。有効数字 4 桁で切り（「0.3678…」）、左右が同じ文になれば桁を増やす
fn pair_text(a: C, b: C) -> (String, String) {
    for sig in 4..=17 {
        let (ta, tb) = (value_text(a, sig), value_text(b, sig));
        if ta != tb || sig == 17 {
            return (ta, tb);
        }
    }
    (value_text(a, 17), value_text(b, 17))
}

/// 値の文（実数は有効数字 `sig` 桁で切って、切ったら「…」。複素数は「1 + 2i」）
pub(crate) fn value_text(z: C, sig: usize) -> String {
    let real = crate::eval::as_real(z);
    if let Some(name) = crate::generic::atoms::name_of(real) {
        return name;
    }
    if real.is_finite() || (z.re.is_infinite() && z.im == 0.0) {
        return real_text(if real.is_finite() { real } else { z.re }, sig);
    }
    if !z.re.is_finite() || !z.im.is_finite() {
        return "（値なし）".into();
    }
    let im = real_text(z.im.abs(), sig);
    let im = if im == "1" { "i".to_string() } else { format!("{im}i") };
    if z.re == 0.0 {
        return if z.im < 0.0 { format!("−{im}") } else { im };
    }
    format!("{} {} {im}", real_text(z.re, sig), if z.im < 0.0 { "−" } else { "+" })
}

/// 実数の文（有効数字 `sig` 桁で切る。整数の部分は全部。切ったら「…」）
fn real_text(v: f64, sig: usize) -> String {
    if v.is_infinite() {
        return if v > 0.0 { "∞".into() } else { "−∞".into() };
    }
    let s = format!("{}", v.abs());
    let sign = if v < 0.0 && s != "0" { "−" } else { "" };
    let (int, frac) = s.split_once('.').unwrap_or((&s, ""));
    let int_digits = if int == "0" { 0 } else { int.len() };
    let lead = if int_digits == 0 { frac.chars().take_while(|&c| c == '0').count() } else { 0 };
    let keep = if int_digits >= sig { 1 } else { (sig - int_digits + lead).max(1) };
    if frac.len() <= keep {
        format!("{sign}{s}")
    } else {
        format!("{sign}{int}.{}…", &frac[..keep])
    }
}

/// 0 でない差の文。0 に丸まるほど小さければ、桁を付けて
pub(crate) fn gap_text(v: f64) -> String {
    let text = crate::critical::num_text(v);
    if text == "0" && v != 0.0 { tiny_text(v) } else { text }
}

/// 小さな差の文（有効数字 3 桁。−1.85×10⁻¹⁷）
fn tiny_text(v: f64) -> String {
    let s = format!("{:.2e}", v.abs());
    let (m, e) = s.split_once('e').unwrap_or((&s, "0"));
    let raised: String = e.chars().map(|c| if c == '-' { '⁻' } else { "⁰¹²³⁴⁵⁶⁷⁸⁹".chars().nth(c as usize - '0' as usize).unwrap_or(c) }).collect();
    format!("{}{m}×10{raised}", if v < 0.0 { "−" } else { "" })
}

/// 数値の比べだけでは決められない関係の、左 − 右 の本当の符号と差（差が 0 なら None）。調べるのは、
///
/// - 値の差が丸めの許しの中にあるもの
/// - f64 に収まらずに ±∞ になったもの（$10^{400}=10^{500}$）・余りや床関数のように、大きい数の丸めで値が大きく変わるもの（$3^{100}\bmod7$）
///
/// ≈、厳密の道に無い式、50 桁でも 0 と見分けられない差は None（今までの数値の比べのまま）。
/// 小数は、書いてある桁で終わる数として比べる（$\pi=3.141592654$ は偽、$0.1+0.2=0.3$ は真。丸めた値だと言うなら ≈）
///
/// 使ったスライダー `used` は、値が整数のときだけ、その値を入れて比べる
fn exact_order(link: &Link, used: &[String], params: &Params, a: C, b: C) -> Option<(std::cmp::Ordering, Option<f64>)> {
    // 数値の差が丸めの許しの中なのに、厳密の道の差が大きいのは、どちらかの計算が違う。どちらも信じない
    let agrees = |found: &(std::cmp::Ordering, Option<f64>)| {
        let scale = a.norm().max(b.norm());
        !scale.is_finite() || steep(&link.l) || steep(&link.r) || !near(a, b) || found.1.is_none_or(|gap| gap.abs() <= 1e-5 * (1.0 + scale))
    };
    ordered(link, used, params, a, b).filter(agrees)
}

/// 1 のべき根の有理数倍の和どうしが、ちょうど等しいか（違うときの大小は、ここでは決めない）
fn by_unit_roots(link: &Link, params: &Params) -> Option<(std::cmp::Ordering, Option<f64>)> {
    let given = |e: &Expr| e.substitute(&|n: &str| params.get(n).filter(|v| v.im == 0.0 && v.re.fract() == 0.0).map(|v| Expr::Num(v.re)));
    crate::unit_roots::equal(&given(&link.l), &given(&link.r)).filter(|t| *t).map(|_| (std::cmp::Ordering::Equal, None))
}

/// 丸めの許しの中の差を、書いたとおりの式の分数の計算で決める（スライダー n = 40 のときの 2⁻ⁿ と 0）
fn by_fractions(link: &Link, params: &Params, a: C, b: C) -> Option<(std::cmp::Ordering, Option<f64>)> {
    use crate::exact::{fractions, num};
    // 定義の中の桁の長い数は、この計算では丸めた値になる
    if link.numeric || link.rel == Rel::Approx || !near(a, b) || link.has_decimals() || !crate::expand::current_defs().digits.is_empty() {
        return None;
    }
    let value = |text: &str| match fractions::value(text, params)? {
        fractions::Value::Number(q) => Some(q),
        _ => None,
    };
    let gap = value(&link.l_text)? - value(&link.r_text)?;
    let s = num::sign(&gap);
    Some((s.cmp(&0), (s != 0).then(|| gap.to_f64().value())))
}

/// 線積分・面積分の等式（グリーンの定理の両辺など）: 左右を別々に、範囲ごと式のまま計算した値が同じか。違うときは何も言わない
/// （展開した式には積分の範囲が残らないので、書いた文から計算し直す）
fn by_values(link: &Link, params: &Params, a: C, b: C) -> Option<(std::cmp::Ordering, Option<f64>)> {
    // 数値で求めた面積分は、丸めの許しより大きくずれる（半球の上の 0 が 6·10⁻⁹ になった）
    // 端で発散する積分も（$\int_0^1t^{-1/3}(1-t)^{-2/3}dt$ は、$1-t$ の丸めで 2·10⁻⁸ ずれる）
    let slack = link.on_surface() || [&link.l_text, &link.r_text].iter().any(|t| t.contains("@int("));
    if link.rel == Rel::Approx || !near(a, b) && !(slack && nearly(a, b)) {
        return None;
    }
    // 端に文字のある積分の導関数の値 F'(1) は、式のまま開いてから
    if let Some([l, r]) = &link.exact {
        let open = [l, r].map(|e| crate::views::leibniz::opened(e, params));
        if open.iter().any(Option::is_some) {
            let [p, q] = [(&open[0], l), (&open[1], r)].map(|(o, e)| o.clone().unwrap_or_else(|| e.clone()));
            let gap = crate::exact::vanish::expr_with(&crate::diff::sub(p, q), params, &[]).ok()?.0;
            return crate::exact::vanish::vanishes(&gap).then_some((std::cmp::Ordering::Equal, None));
        }
    }
    let endless = ["@int(", "@sum(", "@prod(", "@res("];
    let path = [&link.l_text, &link.r_text].iter().any(|t| t.contains("@intset("));
    if !path && ![&link.l_text, &link.r_text].iter().any(|t| endless.iter().any(|w| t.contains(w))) {
        return None;
    }
    let equal = Some((std::cmp::Ordering::Equal, None));
    let term = |e: &Expr| crate::exact::special_integrals::opened(e, params);
    // K(m)・erf で書ける積分（検算 q11）
    if let Some([l, r]) = &link.exact {
        let plain = |e: &Expr| crate::exact::convert::Converter::new(&crate::expand::current_defs(), params).term(e).ok();
        let both = crate::exact::with_work_limit(RECHECK_WORK, || match (term(l), term(r)) {
            (None, None) => None,
            (p, q) => Some(crate::exact::term::sub(p.or_else(|| plain(l))?, q.or_else(|| plain(r))?)),
        });
        if both.0.is_some_and(|gap| gap.is_zero() || crate::limits_state::shown_zero(&gap)) {
            return equal;
        }
    }
    // 折れ目で区切った積分の和（$\int_{-\infty}^\infty f\,dx$、$f$ は場合分け）
    if let Some([l, r]) = &link.exact {
        let cut = [l, r].map(|e| crate::judge::kinks::areas(e, params));
        if cut.iter().any(Option::is_some) {
            let [p, q] = [(&cut[0], l), (&cut[1], r)].map(|(c, e)| plain_term(c.as_ref().unwrap_or(e), params));
            let gap = p.zip(q).map(|(p, q)| crate::exact::term::sub(p, q));
            if gap.is_some_and(|gap| gap.is_zero() || crate::limits_state::shown_zero(&gap)) {
                return equal;
            }
        }
    }
    let value = |text: &str| if let crate::exact::Outcome::Found(t) = crate::exact::evaluate(text, params).outcome { Some(t) } else { None };
    // 閉じた形の無い側は、書いたままの式で
    let side = |k: usize, text: &str| value(text).or_else(|| {
        let e = &link.exact.as_ref().filter(|_| !path)?[k];
        crate::exact::with_work_limit(RECHECK_WORK, || crate::exact::convert::Converter::new(&crate::expand::current_defs(), params).term(e).ok()).0
    });
    let gap = crate::exact::term::sub(side(0, &link.l_text)?, side(1, &link.r_text)?);
    let shown = if path { crate::exact::vanish::vanishes(&gap) } else { gap.is_zero() || crate::limits_state::shown_zero(&gap) };
    if shown { equal } else { None }
}

/// 式の厳密な値（仕事の上限つき）
fn plain_term(e: &Expr, params: &Params) -> Option<crate::exact::term::Term> {
    crate::exact::with_work_limit(RECHECK_WORK, || crate::exact::convert::Converter::new(&crate::expand::current_defs(), params).term(e).ok()).0
}

/// 端の動く積分の極限・導関数を開いた両辺の値と、差の符号。開くものが無いか、決まらなければ None
fn opened_sides(l: &Expr, r: &Expr, params: &Params) -> Option<(crate::exact::term::Term, crate::exact::term::Term, i32)> {
    let open = [l, r].map(|e| crate::views::leibniz::opened(e, params));
    if open.iter().all(Option::is_none) {
        return None;
    }
    let closed = |e: &Expr| crate::exact::special_integrals::opened(e, params).or_else(|| crate::exact::convert::Converter::new(&crate::expand::current_defs(), params).term(e).ok());
    crate::exact::with_work_limit(RECHECK_WORK, || {
        let (p, q) = (closed(open[0].as_ref().unwrap_or(l))?, closed(open[1].as_ref().unwrap_or(r))?);
        let gap = crate::exact::term::sub(p.clone(), q.clone());
        let sign = if gap.is_zero() || crate::limits_state::shown_zero(&gap) { 0 } else { crate::exact::values::real_sign(&gap)? };
        Some((p, q, sign))
    })
    .0
}

/// $\lim_{x\to\infty}\int_0^x\frac{\sin t}t\,dt=\frac\pi2$ のように、端の動く積分の極限の等式。ゆっくり収束する積分は、x を大きくした数値では
/// 極限が決まらないので、広義積分の閉じた形で比べる
pub(crate) fn far_end_row(source: &str, params: &Params) -> Option<Result<Plot, String>> {
    if !source.contains("@lim(") || source.contains(['⦃', ';']) || ["@forall(", "@exists("].iter().any(|h| source.contains(h)) {
        return None;
    }
    let Ok(crate::parser::Formula::Chain(c)) = crate::parser::parse_formula(source, &crate::expand::names()) else { return None };
    let ([l, r], [crate::parser::Rel::Eq]) = (&c.exprs[..], &c.rels[..]) else { return None };
    let far = |e: &Expr| matches!(e, Expr::Binder { op, args, .. } if op == "lim" && args.first().is_some_and(|a| a.infinity_sign().is_some()));
    if !far(l) && !far(r) {
        return None;
    }
    let (p, q, sign) = crate::expand::isolated(|| opened_sides(l, r, params))?;
    let kind = if sign == 0 {
        "成り立つ（真）（極限を広義積分に直して、閉じた形で比べました）".to_string()
    } else {
        let show = |t: &crate::exact::term::Term| crate::complex_rows::number(t).map(|z| value_text(z, 6));
        format!("成り立たない（偽）（左 {}、右 {}）", show(&p)?, show(&q)?)
    };
    crate::expand::set_kind(kind);
    Some(Ok(Plot::Multi(Vec::new())))
}

/// 標本からの値の入った両辺（探した最大・見積もった極限）を、書いた式のまま、厳密の道だけで比べる
fn as_written(link: &Link, params: &Params) -> Option<(std::cmp::Ordering, Option<f64>)> {
    let [l, r] = link.exact.as_ref()?;
    // 書いた小数は桁のとおり。定義の中の丸めた値は使わない
    let decimals = if link.only_written_decimals([l, r]) { Decimals::AsWritten } else { Decimals::Unknown };
    if let Some((order, _)) = compare_terms(l, r, true, decimals, params) {
        return Some((order, None));
    }
    // 印の無い側は、展開した式でもよい（$\partial f/\partial x$ の値と、差の商の極限）
    if !link.numeric || link.doubts.iter().any(Vec::is_empty) {
        for (l, r) in [(l, &link.r), (&link.l, r)].into_iter().zip(&link.doubts).filter(|(_, d)| !d.is_empty()).map(|(p, _)| p) {
            if let Some((order, _)) = compare_terms(l, r, true, Decimals::Unknown, params) {
                return Some((order, None));
            }
        }
    }
    // $\lim_{x\to\infty}\int_0^xf\,dt$ は、開いて閉じた形にしてから
    if let Some((_, _, s)) = opened_sides(l, r, params) {
        return Some((s.cmp(&0), None));
    }
    // ±∞ へ行く極限・和も
    use crate::limits_state::{eval, State};
    let state = |e: &Expr| match e.infinity_sign() {
        Some(s) => Some(State::Infinite(s > 0)),
        None => crate::expand::isolated(|| eval::of_expr(e, params, eval::LIGHT_WORK)).0.ok(),
    };
    use std::cmp::Ordering::{Greater, Less};
    let order = match (state(l)?, state(r)?) {
        (State::Infinite(a), State::Infinite(b)) => a.cmp(&b),
        (State::Infinite(a), State::Value(_)) => if a { Greater } else { Less },
        (State::Value(_), State::Infinite(b)) => if b { Less } else { Greater },
        _ => return None,
    };
    Some((order, None))
}

/// f64 の桁が足りない比べを、整数・分数のままか、誤差の範囲つきの計算で決める。小数の値があるときは、ごく小さい差は信じない
fn by_terms(link: &Link, used: &[String], params: &Params, a: C, b: C) -> Option<(std::cmp::Ordering, Option<f64>)> {
    if link.numeric {
        return None;
    }
    let given: Params = params.iter().filter(|(n, _)| used.contains(n)).map(|(n, v)| (n.clone(), *v)).collect_tree();
    let small = 1e-9 * (1.0 + a.norm().max(b.norm()));
    compare_exactly(&link.l, &link.r, false, &given).filter(|(_, gap)| gap.is_none_or(|d| d.abs() > small)).map(|(order, _)| (order, None))
}

/// f64 の範囲を超える値を途中に持つ両辺の比べ。スライダーの値を入れた式を厳密の道で比べ、桁が足りなければ、字のままの両辺が同じ式かを見る
fn beyond_range(link: &Link, used: &[String], params: &Params) -> Option<(std::cmp::Ordering, Option<f64>)> {
    if link.numeric {
        return None;
    }
    let given: Params = params.iter().filter(|(n, _)| used.contains(n)).map(|(n, v)| (n.clone(), *v)).collect_tree();
    if let Some((order, _)) = compare_exactly(&link.l, &link.r, false, &given).filter(|(order, _)| order.is_ne()) {
        return Some((order, None));
    }
    let free: Vec<String> = used.iter().filter(|n| link.l.uses_var(n) || link.r.uses_var(n)).cloned().collect();
    let rest: Params = params.iter().filter(|(n, _)| !free.contains(n)).map(|(n, v)| (n.clone(), *v)).collect_tree();
    (!free.is_empty() && crate::discrete::letters::proved(&link.l, &link.r, &free, &[], &rest)).then_some((std::cmp::Ordering::Equal, None))
}

/// [`exact_order`] の計算
fn ordered(link: &Link, used: &[String], params: &Params, a: C, b: C) -> Option<(std::cmp::Ordering, Option<f64>)> {
    // 数値で求めた積分は、丸めの許しより大きくずれることがある（球殻の上の積分 28π が 6·10⁻⁷ ずれた。文書 39）
    if link.rel == Rel::Approx || !near(a, b) && !(link.estimated() && nearly(a, b)) && !steep(&link.l) && !steep(&link.r) {
        return None;
    }
    let [l, r] = link.exact.as_ref()?;
    let rounded = matches!(link.rel, Rel::Eq | Rel::Ne);
    let given: Params = params.iter().filter(|(n, _)| used.contains(n)).map(|(n, v)| (n.clone(), *v)).collect_tree();
    // 書いたままの式どうし。同じ文なら、計算できなくても等しい
    if a.re.is_finite() && link.l_text.split_whitespace().eq(link.r_text.split_whitespace()) {
        return Some((std::cmp::Ordering::Equal, None));
    }
    if link.only_written_decimals([l, r]) {
        // 式に出てこないスライダー（定義や ∂(x,y)/∂(r,θ) の中）も使う。丸めた値なら、使った所で分かる
        if let Some(found) = compare_terms(l, r, rounded, Decimals::AsWritten, params) {
            return Some(found);
        }
    }
    if !link.numeric {
        if let Some(found) = compare_exactly(&link.l, &link.r, rounded, &given) {
            return Some(found);
        }
    }
    // 数値で求めた値・展開で丸めた値は比べに使えない。式の形で決まる積分（奇関数・三角関数の積）を開いて、残りが無ければ比べる
    // 開いても数値の値が残る側は、書いた式のまま厳密の道に渡す
    let open = |e: &Expr| {
        let value = |v: &C| crate::exact::num::rat_of_literal(v.re).map_or(Expr::Num(v.re), |q| crate::judge::literal::written(&q));
        let e = by_definition(&e.substitute(&|v| given.get(v).filter(|_| !by_formula(v, params)).map(value)));
        match crate::expand::expand_exactly(&e, params) {
            (Ok(e), false) => e,
            _ => e,
        }
    };
    let (l, r) = (open(l), open(r));
    let decimals = if link.has_decimals() && link.only_written_decimals([&l, &r]) { Decimals::InRow } else { Decimals::Unknown };
    compare_terms(&l, &r, rounded, decimals, &given)
}

/// 丸めたスライダーの値を使う比べの、値を少し（10⁻⁹ の割合）動かしても変わらない大小。$e^{-a}$（a = 1000/3）と 0・$1-e^{-a}$ と 1 のように、
/// 差が f64 の桁に入らないだけで、スライダーの値の丸めのせいではないとき。丸めのせいの差（$a=1.4142135623730951$ の $a^2$ と 2）は、動かすと向きが変わる
fn steady(link: &Link, used: &[String], params: &Params, a: C, b: C) -> Option<(std::cmp::Ordering, Option<f64>)> {
    if link.numeric || link.rel == Rel::Approx || !near(a, b) || used.len() > 4 {
        return None;
    }
    let given: Params = params.iter().filter(|(n, _)| used.contains(n)).map(|(n, v)| (n.clone(), *v)).collect_tree();
    let first = compare_exactly(&link.l, &link.r, false, &given).filter(|f| f.0 != std::cmp::Ordering::Equal)?;
    let same = |name: &str, by: f64| {
        let mut moved = given.clone();
        moved.entry(name.to_string()).and_modify(|v| *v += by * (1.0 + v.norm()));
        compare_exactly(&link.l, &link.r, false, &moved).is_some_and(|f| f.0 == first.0)
    };
    given.keys().all(|n| same(n, 1e-9) && same(n, -1e-9)).then_some(first)
}

/// 正確な値の分かる式で書いたスライダーか
fn by_formula(name: &str, params: &Params) -> bool {
    crate::exact::convert::written_term(name, params).is_some()
}

/// 定義から値がすぐ決まる極限を開いた式:
///
/// - 整数 k での片側の極限の中の $\lfloor t\rfloor$・$\lceil t\rceil$ は、k のすぐ隣では定数
/// - $\lim_{x\to\infty}\int_a^xg(t)\,dt$ は広義積分 $\int_a^\infty g(t)\,dt$（$x\to-\infty$・下の端も同じ）
/// - ラプラス変換の点での値 $\mathcal L\{f\}(s)$ は $\int_0^\infty f(t)e^{-st}\,dt$
fn by_definition(e: &Expr) -> Expr {
    e.rewrite(&|x| {
        if let Expr::Op { op, args } = x {
            let ([Expr::Binder { op: inner, var: t, args: none, body }, Expr::Var(_), s], "at") = (&args[..], op.as_str()) else { return None };
            if inner != "laplace" || !none.is_empty() || s.uses_var(t) {
                return None;
            }
            // 関数の名前だけなら、変換の変数で呼ぶ
            let me = Expr::Var(t.clone());
            let body = match &**body {
                Expr::Var(n) if matches!(crate::expand::current_defs().get(n), Some(crate::expand::Def::Function { args, .. }) if args.len() == 1) => {
                    Expr::Apply { name: n.clone(), primes: 0, args: vec![me.clone()] }
                }
                b => b.clone(),
            };
            let bin = |op, a: Expr, b: Expr| Expr::Bin(op, Box::new(a), Box::new(b));
            let decay = bin(BinOp::Pow, Expr::Const(crate::parser::Constant::E), Expr::Neg(Box::new(bin(BinOp::Mul, s.clone(), me))));
            return Some(Expr::Binder { op: "int".into(), var: t.clone(), args: vec![Expr::Num(0.0), Expr::Num(f64::INFINITY)], body: Box::new(bin(BinOp::Mul, body, decay)) });
        }
        let Expr::Binder { op, var, args, body } = x else { return None };
        if op != "lim" {
            return None;
        }
        let me = |e: &Expr| matches!(e, Expr::Var(v) if v == var);
        let end = args.first()?;
        if let (Some(_), Expr::Binder { op, var: t, args: ends, body: inner }) = (end.infinity_sign(), &**body) {
            let [lo, hi] = &ends[..] else { return None };
            if op != "int" || t == var || inner.uses_var(var) {
                return None;
            }
            let ends = match (me(lo), me(hi)) {
                (false, true) if !lo.uses_var(var) => vec![lo.clone(), end.clone()],
                (true, false) if !hi.uses_var(var) => vec![end.clone(), hi.clone()],
                _ => return None,
            };
            return Some(Expr::Binder { op: op.clone(), var: t.clone(), args: ends, body: inner.clone() });
        }
        let side = match args.get(1)? {
            Expr::Num(v) => *v,
            Expr::Neg(v) => if let Expr::Num(v) = **v { -v } else { return None },
            _ => return None,
        };
        let k = match end {
            Expr::Num(v) if v.fract() == 0.0 => *v,
            Expr::Neg(v) => if let Expr::Num(v) = **v { -v } else { return None },
            _ => return None,
        };
        if side == 0.0 || k.fract() != 0.0 {
            return None;
        }
        let plain = crate::expand::expand(body, &Params::new()).ok()?;
        let changed = std::cell::Cell::new(false);
        let flat = plain.rewrite(&|x| match x {
            Expr::Call(f @ (Func::Floor | Func::Ceil), v) if v.len() == 1 && me(&v[0]) => {
                changed.set(true);
                Some(Expr::Num(match (f, side > 0.0) {
                    (Func::Floor, false) => k - 1.0,
                    (Func::Ceil, true) => k + 1.0,
                    _ => k,
                }))
            }
            _ => None,
        });
        // 極限の文字が残らなければ、その値
        changed.get().then(|| if flat.uses_var(var) { Expr::Binder { op: op.clone(), var: var.clone(), args: args.clone(), body: Box::new(flat) } } else { flat })
    })
}

/// 値の差が、丸めの許しの中か（f64 に収まらない値も）
fn near(a: C, b: C) -> bool {
    let scale = a.norm().max(b.norm());
    !scale.is_finite() || (a - b).norm() <= 1e-9 * (1.0 + scale)
}

/// 誤差の見積もりが目標に届かない積分の注の頭（`expand.rs` の `general_region` など）
pub(crate) const ROUGH: &str = "積分の誤差の見積もりが目標";

/// 集合からなぞって見つけた縁の上の積分の注の頭（「境界は 1 本の曲線…」。`expand.rs`）。縁の検算（`boundary::integral::self_check`）は
/// 相対 10⁻⁵ までなので、それより細かい差は、なぞった縁の誤差かもしれない
const TRACED: [&str; 2] = ["境界は ", "曲面の縁は "];

/// 値の差が、数値で求めた積分の誤差かもしれないほど小さいか
fn nearly(a: C, b: C) -> bool {
    (a - b).norm() <= 1e-5 * (1.0 + a.norm().max(b.norm()))
}

/// 引数の少しの違いで値が大きく変わる関数（余り・床関数・約数）を使っているか
fn steep(e: &Expr) -> bool {
    let found = std::cell::Cell::new(false);
    e.rewrite(&|x| {
        found.set(found.get() || matches!(x, Expr::Call(Func::Mod | Func::Floor | Func::Ceil | Func::Gcd | Func::Lcm, _)));
        None
    });
    found.get()
}

/// 極限の主張（[`limits`]）の、式 l と r の差の符号。厳密の道で決められなければ None
fn sign_between(l: &Expr, r: &Expr) -> Option<std::cmp::Ordering> {
    compare_exactly(l, r, false, &Params::new()).map(|(order, _)| order)
}

/// [`sign_between`] に、スライダーの値を入れたもの
pub(crate) fn sign_of_difference(l: &Expr, r: &Expr, params: &Params) -> Option<std::cmp::Ordering> {
    compare_exactly(l, r, false, params).map(|(order, _)| order)
}

/// l − r の符号と差（0 なら None）を、整数・分数のままの計算か、誤差の範囲つきの計算で。`plain` なら、小数のある式は比べない。`given` は、値を入れるスライダー
fn compare_exactly(l: &Expr, r: &Expr, plain: bool, given: &Params) -> Option<(std::cmp::Ordering, Option<f64>)> {
    compare_terms(l, r, plain, Decimals::Unknown, given)
}

/// $\tanh u=\pm\left(1-\frac{2}{e^{2\lvert u\rvert}+1}\right)$。±1 との差が、桁あふれせずに残る
fn open_tanh(t: &crate::exact::term::Term) -> crate::exact::term::Term {
    use crate::exact::term::{add, call, div, mul, pow, Term};
    use crate::functions::Func;
    let all = |v: &[Term]| v.iter().map(open_tanh).collect::<Vec<_>>();
    match t {
        Term::Add(v) => add(all(v)),
        Term::Mul(v) => mul(all(v)),
        Term::Pow(b, e) => pow(open_tanh(b), open_tanh(e)),
        Term::Fn(Func::Tanh, v) if v.len() == 1 => {
            let Some(at) = crate::exact::ode::real_value(&v[0]).filter(|x| x.abs() > 1.0) else { return t.clone() };
            let s = if at > 0.0 { 1 } else { -1 };
            let grown = call(Func::Exp, vec![mul(vec![Term::int(2 * s), v[0].clone()])]);
            add(vec![Term::int(s), div(Term::int(-2 * s), add(vec![grown, Term::one()]))])
        }
        _ => t.clone(),
    }
}

/// 書いた形だけで決まる符号: 0 でない数と、正の数のべき（どんなに小さくても正。$e^{-10^{20}}$）の積
pub(crate) fn written_sign(t: &crate::exact::term::Term) -> Option<i32> {
    use crate::exact::{ode, term::Term};
    match t {
        Term::Mul(v) => v.iter().try_fold(1, |s, u| Some(s * written_sign(u)?)),
        Term::Pow(b, e) => (written_sign(b)? > 0 && ode::real_value(e).is_some()).then_some(1),
        Term::Fn(crate::functions::Func::Exp, v) => ode::real_value(v.first()?).map(|_| 1),
        // 和は、打ち消し合うかもしれないので見ない
        Term::Num(_) | Term::Atom(_) => ode::real_value(t).filter(|v| *v != 0.0).map(|v| if v > 0.0 { 1 } else { -1 }),
        _ => None,
    }
}

/// 正の数の積とべきだけの式の対数 $\ln t$（値が大きすぎて・小さすぎて持てない数どうしを比べる）
fn log_of(t: &crate::exact::term::Term) -> Option<crate::exact::term::Term> {
    use crate::exact::term::{add, call, mul, Term};
    use crate::functions::Func;
    match t {
        Term::Mul(v) => v.iter().map(log_of).collect::<Option<Vec<_>>>().map(add),
        Term::Pow(b, e) => Some(mul(vec![(**e).clone(), log_of(b)?])),
        Term::Fn(Func::Exp, v) => v.first().cloned(),
        _ if written_sign(t) == Some(1) => Some(call(Func::Ln, vec![t.clone()])),
        _ => None,
    }
}

/// 0 でない実数の差の符号と、f64 に収まる差の大きさ。0 と見分けられなければ、桁を増やす（$1-\tanh100$ は 10⁻⁸⁷、$1-\cos10^{-20}$ は 10⁻⁴⁰）。
/// どこまで増やしても 0 を含むなら None（0 かもしれない）
pub(crate) fn sure_sign(diff: &crate::exact::term::Term) -> Option<(i32, Option<f64>)> {
    let diff = open_tanh(diff);
    if let Some(s) = written_sign(&diff) {
        return Some((s, None));
    }
    // 差がちょうど 0 の式（恒等式に点を入れたもの）は、下の並びをどこまで進んでも 0 を含む。いちばん高い精度で先に確かめ、途中の精度を省く
    if [96, 768, crate::exact::ball::FINEST].iter().all(|&p| crate::exact::ball::eval(&diff, p).is_ok_and(|d| d.contains_zero())) {
        return None;
    }
    let d = [64, 512, 2048, 4060].iter().find_map(|&bits| crate::exact::ball::value(&diff, bits).ok().filter(|d| !d.contains_zero()))?;
    d.is_real().then(|| (if d.re.sign() == dashu::base::Sign::Positive { 1 } else { -1 }, Some(d.to_f64().0)))
}

/// 式の中の小数の出どころ
#[derive(Clone, Copy, PartialEq)]
enum Decimals {
    /// 書いたままの式（定義の中も）。桁の長い数も、文に書いてある桁で読む
    AsWritten,
    /// 展開した式だが、小数は全部、行に書いてある
    InRow,
    /// 展開の途中で丸めた数かもしれない
    Unknown,
}

/// [`compare_exactly`]。`decimals` は、式の中の小数が、利用者の書いた桁のとおりか
fn compare_terms(l: &Expr, r: &Expr, plain: bool, decimals: Decimals, given: &Params) -> Option<(std::cmp::Ordering, Option<f64>)> {
    use crate::exact::{ball, num, term};
    use std::cmp::Ordering;
    let of_rat = |q: &num::Rat| match num::sign(q) {
        0 => (Ordering::Equal, None),
        s => (s.cmp(&0), Some(ball::Ball::rat(q, 64).to_f64().0)),
    };
    let defs = crate::expand::current_defs();
    let (found, _) = crate::exact::with_work_limit(RECHECK_WORK, || {
        let mut c = crate::exact::convert::Converter::new(&defs, given);
        c.as_written = decimals == Decimals::AsWritten;
        let (l, r) = (c.term(l).ok()?, c.term(r).ok()?);
        if match decimals {
            Decimals::AsWritten => c.rounded,
            Decimals::InRow => false,
            Decimals::Unknown => plain && c.literal_decimal,
        } {
            return Some(None);
        }
        let (l0, r0) = (l.clone(), r.clone());
        let diff = term::sub(l, r);
        // 式の形で 0 と示せる差（展開・根号と三角関数の書き直し）も
        if let (false, Some(s)) = (diff.is_zero() || diff.as_rat().is_some(), written_sign(&diff)) {
            return Some(Some((s.cmp(&0), None)));
        }
        if diff.is_zero() || plain && diff.is_number() && crate::limits_state::apart(&diff).is_none() && crate::limits_state::shown_zero(&diff) {
            return Some(Some((Ordering::Equal, None)));
        }
        if let Some(q) = diff.as_rat() {
            return Some(Some(of_rat(q)));
        }
        if let Some((s, gap)) = sure_sign(&diff) {
            return Some(Some((s.cmp(&0), gap)));
        }
        // 1 つの数にすると大きすぎるもの（$2^{2^{40}}$ と 4）は、対数で比べる
        if let (Some(p), Some(q)) = (log_of(&l0), log_of(&r0)) {
            let gap = term::sub(p, q);
            if let Some((s, _)) = sure_sign(&gap) {
                return Some(Some((s.cmp(&0), None)));
            }
            if crate::limits_state::shown_zero(&gap) {
                return Some(Some((Ordering::Equal, None)));
            }
        }
        let d = ball::value(&diff, 64).ok()?;
        let ((re, im), rad) = (d.to_f64(), d.rad.to_f64());
        if !re.is_finite() {
            // f64 に収まらない差（e¹⁰⁰⁰ − e¹⁰⁰¹）
            return (d.is_real() && !d.contains_zero()).then(|| Some((re.total_cmp(&0.0), Some(re))));
        }
        // 実数でない差（複素数の値の等式）: 誤差の範囲が 0 を含まなければ、等しくない
        if plain && !d.is_real() && im.abs() > rad && !d.contains_zero() {
            return Some(Some((Ordering::Greater, Some(re.hypot(im)))));
        }
        // 誤差の範囲が 0 を含まない（虚部は 0 とみなせる）
        (re.abs() > 2.0 * rad && im.abs() <= rad).then(|| Some((re.total_cmp(&0.0), Some(re))))
    });
    match found {
        Some(answer) => answer,
        // 200! = 300!・3¹⁰⁰ mod 7 のように、文の判定の計算でなら分数に決まるもの
        None => {
            let (l, r) = (crate::judge::rational(l)?, crate::judge::rational(r)?);
            Some(of_rat(&(l - r)))
        }
    }
}

/// 式に、∞ か、∞ まで続く極限・和・積分が入っているか（無いのに値が ±∞ なら、f64 に収まらなかっただけかもしれない）
fn speaks_of_infinity(e: &Expr) -> bool {
    let found = std::cell::Cell::new(false);
    e.rewrite(&|x| {
        found.set(found.get() || x.infinity_sign().is_some() || matches!(x, Expr::Binder { .. } | Expr::Op { .. }));
        None
    });
    found.get()
}

/// 許す差の文（0.005・0.0031416）
fn short(v: f64) -> String {
    let s = format!("{v:.8}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// 主張の行に置ける式か（組・リスト・行列・常微分方程式のプライム・条件・文字列は、主張の行にしない）
fn claim_shape(e: &Expr) -> bool {
    if matches!(e, Expr::Tuple(_) | Expr::List(..) | Expr::Matrix { .. } | Expr::Text(_)) {
        return false;
    }
    let ok = std::cell::Cell::new(true);
    e.rewrite(&|node| {
        // 添字の付いた特殊関数の節 A_n^r・C_n^r（名前は文字列。文書 21 の RD2）は、添字・引数だけを見る（RD4 の #934）
        if let Expr::Op { op, args } = node {
            if op == crate::parser::SUBCALL {
                if !args.iter().skip(1).filter(|a| !matches!(a, Expr::Text(t) if t.is_empty())).all(claim_shape) {
                    ok.set(false);
                }
                return Some(node.clone());
            }
        }
        if matches!(node, Expr::Prime { .. } | Expr::Text(_)) {
            ok.set(false);
        }
        None
    });
    ok.get()
}

/// 定義の行の左辺か: 座標でない 1 つの名前（パラメータ・点・初項 `a1`）・数列の項 `a_(n+1)`・定義した関数の頭 `f(x)`
fn is_definition(l: &Expr) -> bool {
    match l {
        Expr::Var(name) => coord_index(name).is_none(),
        // 値が行列の名前の成分 Q_{2,1} は、決まった値（文書 32 の BA12）
        Expr::Index { name, index } => !(matches!(&**index, Expr::Tuple(v) if v.len() == 2) && crate::expand::is_matrix_name(name)),
        Expr::Apply { primes: 0, .. } => crate::expand::definition_line(l).is_some(),
        _ => false,
    }
}

/// 座標として動かす名前か（表示の座標・媒介変数・座標系の座標の名前・角度）。パラメータ（スライダー）は座標でない
fn coordinate_name(name: &str, params: &Params, space: &Space) -> bool {
    !params.contains_key(name)
        && (coord_index(name).is_some()
            || is_param_var(name)
            || matches!(name, "theta" | "phi")
            || space.coord_names.as_ref().is_some_and(|ns| ns.iter().any(|n| n == name)))
}

fn uses_coordinates(e: &Expr, params: &Params, space: &Space) -> bool {
    let mut vars = Vec::new();
    e.collect_vars(&mut vars);
    vars.iter().any(|v| coordinate_name(v, params, space))
}

/// 座標を使う等式 l = r が恒等式か: 表示範囲の広さの箱・原点のまわり・正の側の 80 点で、両辺が数になる所の全部で等しいか
/// （5 点以上で比べられたとき）。片方だけが実数の点（$\sqrt[3]{x}$ と $x^{1/3}$ の $x < 0$）は比べない。
/// 式を計算できない（決めていない名前など）なら None
fn identity(l: &Expr, r: &Expr, params: &Params, space: &Space) -> Option<bool> {
    // 番号ごとの条件の節は、遠くで値がどれも 1 になり、違う式も同じに見える
    if crate::orbit::inside(l) || crate::orbit::inside(r) {
        return Some(false);
    }
    let consts = space.with_hidden(params);
    let mut vars = Vec::new();
    l.collect_vars(&mut vars);
    r.collect_vars(&mut vars);
    vars.retain(|v| coordinate_name(v, params, space) && !consts.contains_key(v));
    let refs: Vec<&str> = vars.iter().map(String::as_str).collect();
    let pl = Program::compile_with(l, &refs, &consts).ok()?;
    let pr = Program::compile_with(r, &refs, &consts).ok()?;
    let reach = crate::expand::reach();
    // 決まった点（線形合同法）: 箱 [−R, R]、原点のまわり [−1.2, 1.2]、正の側 [0, 4]
    let mut seed: u64 = 0x2545_F491_4F6C_DD1D;
    let mut rnd = || {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        (seed >> 11) as f64 / (1u64 << 53) as f64
    };
    let n = 80;
    let mut cols: Vec<Vec<f64>> = vec![Vec::with_capacity(n); refs.len()];
    for k in 0..n {
        let (lo, hi) = match k % 5 {
            0 | 1 => (-reach, reach),
            2 | 3 => (-1.2, 1.2),
            _ => (0.0, 4.0),
        };
        for col in cols.iter_mut() {
            col.push(lo + (hi - lo) * rnd());
        }
    }
    let inputs: Vec<&[f64]> = cols.iter().map(Vec::as_slice).collect();
    let (mut a, mut b) = (vec![C::new(0.0, 0.0); n], vec![C::new(0.0, 0.0); n]);
    pl.eval_batch(&inputs, &mut a);
    pr.eval_batch(&inputs, &mut b);
    let finite = |z: &C| z.re.is_finite() && z.im.is_finite();
    let mut compared = Vec::new();
    for (k, (x, y)) in a.iter().zip(&b).enumerate() {
        if !finite(x) || !finite(y) || crate::eval::as_real(*x).is_finite() != crate::eval::as_real(*y).is_finite() {
            continue;
        }
        if (x - y).norm() > 1e-9 * (1.0 + x.norm().max(y.norm())) {
            return Some(false);
        }
        compared.push(k);
    }
    if compared.len() < 5 {
        return Some(false);
    }
    // 桁落ち（10²⁰ + y = 10²⁰ + x²。文書 21 の RD9）: 比べた点のうち 5 点で、高い精度で確かめ直す
    let points: Vec<Vec<f64>> = (0..5).map(|i| compared[i * compared.len() / 5]).map(|k| cols.iter().map(|c| c[k]).collect()).collect();
    Some(cancelled_in_f64(l, r, &refs, &points, &consts) != Some(true))
}

/// 高い精度の確かめ直しの仕事の量の上限（[`crate::exact::with_work_limit`]。ネイティブで 5 ms ほど）
const RECHECK_WORK: u64 = 20_000;

/// 高い精度の確かめ直しの精度（ビット。約 60 桁）
const RECHECK_BITS: usize = 200;

/// f64 で恒等式に見えた l = r（文書 21 の RD9）を、点 `points`（変数 `vars` の値。f64 で両辺が数になった所から選ぶ）で、
/// 高い精度（[`crate::exact::ball`]。約 60 桁）で確かめ直す。
/// 10²⁰ + y = 10²⁰ + x² は、f64 では 10²⁰ に y・x² が埋もれて両辺がちょうど同じになり、恒等式に見える。
///
/// - どこかの点で $\lvert l - r\rvert > 10^{-35}(1 + \max(\lvert l\rvert, \lvert r\rvert))$ なら Some(true)（f64 の桁落ちで 0 に見えただけで、恒等式でない）
/// - 両辺の差が構造で 0、または計算できた点の全部で差が小さければ Some(false)
/// - 高い精度で計算できない（関数が無い・定義の外・仕事が多すぎる）なら None（今の判定のまま）
pub(crate) fn cancelled_in_f64(l: &Expr, r: &Expr, vars: &[&str], points: &[Vec<f64>], params: &Params) -> Option<bool> {
    use crate::exact::ball::{self, Ball};
    use crate::exact::term::Term;
    let defs = crate::expand::current_defs();
    let (terms, _) = crate::exact::with_work_limit(RECHECK_WORK, || {
        let mut c = crate::exact::convert::Converter::new(&defs, params);
        let bound = || vars.iter().map(|v| (v.to_string(), Term::Sym(v.to_string()))).collect::<Vec<_>>();
        let tl = c.term_with(bound(), l).ok()?;
        let tr = c.term_with(bound(), r).ok()?;
        Some((tl.clone(), tr.clone(), crate::exact::term::sub(tl, tr), c.decimal))
    });
    let (tl, tr, diff, rounded) = terms?;
    if diff.is_zero() {
        return Some(false);
    }
    let mut checked = false;
    for p in points {
        let values: Option<Vec<(String, Ball)>> = vars.iter().zip(p).map(|(v, &x)| Some((v.to_string(), Ball::rat(&crate::exact::num::rat_of_literal(x)?, RECHECK_BITS + 32)))).collect();
        let Some(values) = values else { continue };
        let at = ball::with_values(values, || Some((ball::value(&tl, RECHECK_BITS).ok()?, ball::value(&tr, RECHECK_BITS).ok()?)));
        let Some((a, b)) = at else { continue };
        let d = ball::add(&a, &ball::neg(&b));
        let size = |z: &Ball| {
            let (re, im) = z.to_f64();
            re.hypot(im)
        };
        // 式の小数が丸めた数でなければ、誤差の範囲が 0 を含まないだけで、等しくない（x + 2⁻¹⁴⁰ と x）
        if !rounded && !d.contains_zero() {
            return Some(true);
        }
        let tol = 1e-35 * (1.0 + size(&a).max(size(&b)));
        let rad = d.rad.to_f64();
        if !(rad.is_finite() && size(&a).is_finite() && size(&b).is_finite()) {
            continue;
        }
        if size(&d) - rad > tol {
            return Some(true);
        }
        checked |= rad <= tol;
    }
    checked.then_some(false)
}

/// 桁落ちの物差し（文書 22 の RC4）: f64 の丸め（足し引きする項の大きさの和 Σ|項| の 2⁻⁵² 倍）が、表示範囲の |l − r| の最大の
/// この倍を超えたら、f64 では桁が足りない（曲線の位置が表示範囲のこの割合より大きく揺れる）。
/// 10¹⁵ + y = 10¹⁵ + x²（箱 ±2）は 0.02（刻み 0.125 の階段）、10¹⁰ は 2·10⁻⁷（f64 で足りる。曲線の格子の誤差 10⁻⁴ より小さい）
pub(crate) const CANCEL_RATIO: f64 = 1e-6;

/// 足し引きでつながった項（一番外の和・差・符号だけをほどく）。符号と項
fn additive_terms<'a>(e: &'a Expr, sign: f64, out: &mut Vec<(f64, &'a Expr)>) {
    match e {
        Expr::Bin(BinOp::Add, a, b) => {
            additive_terms(a, sign, out);
            additive_terms(b, sign, out);
        }
        Expr::Bin(BinOp::Sub, a, b) => {
            additive_terms(a, sign, out);
            additive_terms(b, -sign, out);
        }
        Expr::Neg(a) => additive_terms(a, -sign, out),
        _ => out.push((sign, e)),
    }
}

/// 桁落ちを見る格子（今の表示範囲 [`crate::expand::view_box`]。2D は 21 × 21 点で縦の座標は 0、3D は 9³ 点。位置は格子の線からずらす）での `e` の値。
/// 変数は表示中の 3 つの座標。命令列にできなければ None
fn on_cancel_grid(e: &Expr, vars: &[&str], consts: &Params) -> Option<Vec<C>> {
    on_grid(e, vars, consts, &cancel_grid(None, vars.len()))
}

/// 桁落ちを見る格子の大きさ（1 つの座標の点の数と、動かす座標の数。[`on_cancel_grid`]）
fn cancel_grid_size() -> (usize, usize) {
    if flat_view() {
        (21, 2)
    } else {
        (9, 3)
    }
}

/// 桁落ちを見る格子の、座標 `a` の `k` 番目の値（今の表示範囲を n 等分し、格子の線からずらす）
fn cancel_at(a: usize, k: usize) -> f64 {
    const SHIFT: [f64; 3] = [0.37, 0.61, 0.29];
    let b = crate::expand::view_box();
    let (n, _) = cancel_grid_size();
    b[2 * a] + (b[2 * a + 1] - b[2 * a]) * (k as f64 + SHIFT[a]) / n as f64
}

/// 桁落ちを見る格子の点（`width` 個の列。4 つ目からの列と動かさない座標は 0）。`fixed` の座標は動かさない
/// （陽関数の値の座標。式が使わないので、残りの座標の格子だけで足りる。文書 22 の RC16）
fn cancel_grid(fixed: Option<usize>, width: usize) -> Vec<Vec<f64>> {
    let (n, dims) = cancel_grid_size();
    let moving: Vec<usize> = (0..dims).filter(|&a| Some(a) != fixed).collect();
    let total = n.pow(moving.len() as u32);
    let mut cols: Vec<Vec<f64>> = vec![Vec::with_capacity(total); width];
    let values: Vec<Vec<f64>> = (0..dims).map(|a| (0..n).map(|k| cancel_at(a, k)).collect()).collect();
    for k in 0..total {
        let mut idx = [None; 3];
        let mut rest = k;
        for &a in &moving {
            idx[a] = Some(rest % n);
            rest /= n;
        }
        for (a, col) in cols.iter_mut().enumerate() {
            col.push(idx.get(a).copied().flatten().map_or(0.0, |i| values[a][i]));
        }
    }
    cols
}

/// 格子の点 `cols` での `e` の値（変数は `vars`）。命令列にできなければ None
fn on_grid(e: &Expr, vars: &[&str], consts: &Params, cols: &[Vec<f64>]) -> Option<Vec<C>> {
    let prog = Program::compile_with(e, vars, consts).ok()?;
    let total = cols.first().map_or(0, Vec::len);
    let inputs: Vec<&[f64]> = cols.iter().map(Vec::as_slice).collect();
    let mut out = vec![C::new(0.0, 0.0); total];
    prog.eval_batch(&inputs, &mut out);
    Some(out)
}

fn finite_c(z: &C) -> bool {
    z.re.is_finite() && z.im.is_finite()
}

/// 等式 l = r（表示中の座標 `vars` の式）を f64 で計算すると、桁落ちで桁が足りないか（文書 22 の RC4・D4。[`CANCEL_RATIO`]）。
/// 10²⁰ + y = 10²⁰ + x² は差がどこでも 0（文書 21 の RD9）、10¹⁵ + y = 10¹⁵ + x² は差が 0.125 の倍数の階段（RC3 の引き継ぎ）。
/// 本当の恒等式（sin²x + cos²x = 1）も真になる（呼ぶ側が厳密の道で差が 0 と分かれば、まとめない）。足し引きする項が 1 つだけ・格子で値が無いなら偽
pub(crate) fn cancels_in_f64(l: &Expr, r: &Expr, vars: &[&str], consts: &Params) -> bool {
    let mut terms = Vec::new();
    additive_terms(l, 1.0, &mut terms);
    additive_terms(r, -1.0, &mut terms);
    if terms.len() < 2 {
        return false;
    }
    let abs = |e: &Expr| Expr::Call(Func::Abs, vec![e.clone()]);
    let b = |e: Expr| Box::new(e);
    // 項の大きさの和（項が多すぎる式は、両辺の大きさで見積もる）
    let size = if terms.len() <= MAX_SIZED {
        size_of(&terms, &abs)
    } else {
        Expr::Bin(BinOp::Add, b(abs(l)), b(abs(r)))
    };
    let diff = Expr::Bin(BinOp::Sub, b(l.clone()), b(r.clone()));
    let (Some(s), Some(f)) = (on_cancel_grid(&size, vars, consts), on_cancel_grid(&diff, vars, consts)) else { return false };
    let (mut smax, mut fmax, mut any) = (0.0f64, 0.0f64, false);
    for (s, f) in s.iter().zip(&f) {
        if finite_c(s) && finite_c(f) {
            smax = smax.max(s.norm());
            fmax = fmax.max(f.norm());
            any = true;
        }
    }
    any && smax > 0.0 && smax * f64::EPSILON / 2.0 > CANCEL_RATIO * fmax
}

/// 等式 l = r の両辺の差が、格子のどこでも極端に小さい（大きい）とき、差をふつうの大きさにする倍率（10 の累乗）。
/// $10^{-20}(x^2+y^2+z^2-1)=0$ は、値が小さいだけで恒等式ではない。桁落ち（足し引きの丸めと同じ大きさの差）・本当の恒等式は None
pub(crate) fn out_of_scale(l: &Expr, r: &Expr, vars: &[&str], consts: &Params) -> Option<f64> {
    let diff = Expr::Bin(BinOp::Sub, Box::new(l.clone()), Box::new(r.clone()));
    let most = on_cancel_grid(&diff, vars, consts)?.iter().filter(|v| finite_c(v)).map(|v| v.norm()).fold(0.0f64, f64::max);
    if most == 0.0 || (1e-9..1e25).contains(&most) || !most.is_normal() {
        return None;
    }
    // 大きいほうは、どこでも大きいときだけ。遠くだけで大きい式（(x²+y²−1)^64・|z₈| = 2）に掛けると、曲線のある所の値が消える
    let least = on_cancel_grid(&diff, vars, consts)?.iter().filter(|v| finite_c(v) && v.norm() > 0.0).map(|v| v.norm()).fold(f64::INFINITY, f64::min);
    if most > 1.0 && least < 1e12 {
        return None;
    }
    // 小さいほうは、丸めの誤差がその大きさに残っただけ（sin²x + cos²x − 1）かもしれない。高い精度の値と合うときだけ
    if most < 1e-9 && !same_when_precise(l, r, &diff, vars, consts, most) {
        return None;
    }
    Some(10f64.powi(-(most.log10().floor() as i32)))
}

/// l − r の f64 の値が、高い精度（[`crate::exact::ball`]）の値と `most` の 10⁻⁶ まで合うか（格子の、f64 の値が 0 でない点から 5 つ）。計算できなければ偽。
/// f64 の値が 0 の点は比べない: $\sin^2x+\cos^2x-1$ がたまたまちょうど 0 になる点だけを選ぶと、丸めの残りを本当の値と取り違える
fn same_when_precise(l: &Expr, r: &Expr, diff: &Expr, vars: &[&str], consts: &Params, most: f64) -> bool {
    let Some(near) = on_cancel_grid(diff, vars, consts) else { return false };
    let near: Vec<C> = near.iter().map(|v| if v.norm() > 0.0 { *v } else { C::new(f64::NAN, f64::NAN) }).collect();
    precise_at(l, r, &near, vars, consts, &|re, im, k| (re - near[k].re).hypot(im - near[k].im) <= 1e-6 * most)
}

/// 式 `f`（表示中の座標の式。スライダーは今の値）が、高い精度（[`RECHECK_BITS`]。格子の点から 5 つ）でもどこでも 0 か。
/// 0 のとき、f64 の値もちょうど 0 なら Some(true)、丸めの残り（$0.3-0.1-0.2$ の $-3\times10^{-17}$）があれば Some(false)。0 でない・計算できないなら None
pub(crate) fn vanishes_now(f: &Expr, vars: &[&str], consts: &Params) -> Option<bool> {
    let near = on_cancel_grid(f, vars, consts)?;
    precise_at(f, &Expr::Num(0.0), &near, vars, consts, &|re, im, _| re.hypot(im) < 1e-50).then(|| near.iter().all(|v| !finite_c(v) || v.norm() == 0.0))
}

/// 格子での値 `near` がある点から 5 つを選び、l − r の高い精度の値（実部・虚部）と点の番号が、どこでも `fits` か。計算できなければ偽
fn precise_at(l: &Expr, r: &Expr, near: &[C], vars: &[&str], consts: &Params, fits: &dyn Fn(f64, f64, usize) -> bool) -> bool {
    use crate::exact::ball::{self, Ball};
    use crate::exact::term::Term;
    let cols = cancel_grid(None, vars.len());
    let good: Vec<usize> = (0..near.len()).filter(|&k| finite_c(&near[k])).collect();
    if good.is_empty() {
        return false;
    }
    let defs = crate::expand::current_defs();
    let (terms, _) = crate::exact::with_work_limit(RECHECK_WORK, || {
        let mut c = crate::exact::convert::Converter::new(&defs, consts);
        let bound = || vars.iter().map(|v| (v.to_string(), Term::Sym(v.to_string()))).collect::<Vec<_>>();
        Some((c.term_with(bound(), l).ok()?, c.term_with(bound(), r).ok()?))
    });
    let Some((tl, tr)) = terms else { return false };
    (0..5).all(|i| {
        let k = good[(2 * i + 1) * good.len() / 10];
        let values: Option<Vec<(String, Ball)>> =
            vars.iter().zip(&cols).map(|(v, c)| Some((v.to_string(), Ball::rat(&crate::exact::num::rat_of_literal(c[k])?, RECHECK_BITS + 32)))).collect();
        let Some(values) = values else { return false };
        let at = ball::with_values(values, || Some((ball::value(&tl, RECHECK_BITS).ok()?, ball::value(&tr, RECHECK_BITS).ok()?)));
        let Some((a, b)) = at else { return false };
        let (re, im) = ball::add(&a, &ball::neg(&b)).to_f64();
        fits(re, im, k)
    })
}

/// 陽関数「表示中の座標 `axis` = f」の f を f64 で計算する丸め（f の足し引きの項の大きさの和の 2⁻⁵³ 倍）の、描く尺度
/// （桁落ちを見る格子での |座標 − f| の最大）に対する割合（文書 22 の RC16・issue #367）。[`CANCEL_RATIO`] を超えたら桁落ち。
/// [`cancels_in_f64`] の l = 座標・r = f と同じ格子・同じ物差しだが、f は値の座標を使わないので、残りの座標の格子（2D は 21 点・3D は 9² 点）
/// だけで f を計算し、値の座標は格子の両端で |座標 − f| を測る（格子の全部で測った最大と同じ）。丸めは f の項だけで数える
/// （座標そのものの丸めは描き方の誤差で、f をまとめても変わらない）。
/// y = 10²⁰ + x² − 10²⁰ は f がどこでも 0 で、割合は 10⁴ ほど。f の足し引きの項が 1 つ（打ち消しが無い）・格子で値が無いなら 0（格子も計算しない）
pub(crate) fn explicit_rounding(axis: usize, f: &Expr, vars: &[&str], consts: &Params) -> f64 {
    let mut terms = Vec::new();
    additive_terms(f, 1.0, &mut terms);
    if terms.len() < 2 {
        return 0.0;
    }
    let abs = |e: &Expr| Expr::Call(Func::Abs, vec![e.clone()]);
    let size = if terms.len() <= MAX_SIZED { size_of(&terms, &abs) } else { abs(f) };
    let cols = cancel_grid(Some(axis), vars.len());
    let (Some(s), Some(v)) = (on_grid(&size, vars, consts, &cols), on_grid(f, vars, consts, &cols)) else { return 0.0 };
    let (n, dims) = cancel_grid_size();
    let ends: Vec<f64> = if axis < dims { vec![cancel_at(axis, 0), cancel_at(axis, n - 1)] } else { vec![0.0] };
    let (mut smax, mut fmax) = (0.0f64, 0.0f64);
    // 丸めの幅が表示範囲にかかる点での丸め（遠くで値が大きい式 $\sum(-1)^k\binom{100}{k}x^k$ も、見えている所の桁が足りなければ描けない）
    let (mut seen, height) = (0.0f64, ends[ends.len() - 1] - ends[0]);
    for (s, v) in s.iter().zip(&v) {
        if finite_c(s) && finite_c(v) {
            let r = s.norm() * f64::EPSILON / 2.0;
            if height > 0.0 && ends[0] <= v.re + r && v.re - r <= ends[1] {
                seen = seen.max(s.norm());
            }
            smax = smax.max(s.norm());
            for &y in &ends {
                fmax = fmax.max((C::new(y, 0.0) - v).norm());
            }
        }
    }
    if smax == 0.0 {
        return 0.0;
    }
    let near = if height > 0.0 { seen / height } else { 0.0 };
    (smax / fmax).max(near) * f64::EPSILON / 2.0
}

/// 大きさの和を作る項の数の上限
const MAX_SIZED: usize = 4096;

/// 項の大きさの和 Σ|項|（二分木にして、深さを log にする）
fn size_of(terms: &[(f64, &Expr)], abs: &dyn Fn(&Expr) -> Expr) -> Expr {
    match terms {
        [] => Expr::Num(0.0),
        [(_, t)] => abs(t),
        _ => {
            let (a, b) = terms.split_at(terms.len() / 2);
            Expr::Bin(BinOp::Add, Box::new(size_of(a, abs)), Box::new(size_of(b, abs)))
        }
    }
}

/// `e`（表示中の座標の式）が、`l − r` の値がある格子の点の全部で値を持つか（まとめた式が元の式の定義される所を落とさないか。文書 22 の RC4）
pub(crate) fn defined_wherever(e: &Expr, l: &Expr, r: &Expr, vars: &[&str], consts: &Params) -> bool {
    let diff = Expr::Bin(BinOp::Sub, Box::new(l.clone()), Box::new(r.clone()));
    let (Some(v), Some(f)) = (on_cancel_grid(e, vars, consts), on_cancel_grid(&diff, vars, consts)) else { return false };
    v.iter().zip(&f).all(|(v, f)| !finite_c(f) || finite_c(v))
}

/// どの実数でも値を持つ式か（形だけで決める。和・差・積・数で割る・0 以上の整数乗・正の数の累乗・どこでも定義される関数）。
/// 分からなければ偽（まとめた式を元の式の定義される所で切る。文書 22 の RC4）
pub(crate) fn defined_everywhere(e: &Expr) -> bool {
    use crate::parser::Constant;
    use Func::*;
    match e {
        Expr::Num(_) | Expr::Const(_) | Expr::Var(_) => true,
        Expr::Neg(a) => defined_everywhere(a),
        Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul, a, b) => defined_everywhere(a) && defined_everywhere(b),
        Expr::Bin(BinOp::Div, a, b) => defined_everywhere(a) && matches!(**b, Expr::Num(v) if v != 0.0),
        Expr::Bin(BinOp::Pow, a, b) => match (&**a, &**b) {
            (_, Expr::Num(k)) if *k >= 0.0 && k.fract() == 0.0 => defined_everywhere(a),
            (Expr::Num(v), _) if *v > 0.0 => defined_everywhere(b),
            (Expr::Const(Constant::E | Constant::Pi), _) => defined_everywhere(b),
            _ => false,
        },
        Expr::Call(f, args) => {
            matches!(f, Sin | Cos | Exp | Sinh | Cosh | Tanh | Atan | Asinh | Abs | Floor | Ceil | Round | Sign | Erf | Erfc | Min | Max)
                && args.iter().all(defined_everywhere)
        }
        _ => false,
    }
}

/// 桁落ちした等式 l = r を、厳密の道（[`crate::exact::term::Term`]。数は分数で持つので桁落ちしない）で両辺の差にまとめた式（文書 22 の RC4・D4）
pub(crate) struct Combined {
    /// まとめた差 l − r（エンジンの式。座標・パラメータの名前は書いたまま）
    pub expr: Expr,
    /// まとめた差の LaTeX（読み方の行）
    pub tex: String,
    /// 打ち消し合った項（書いたままの形の LaTeX。足し引きでつながった項のうち、厳密の道で和が 0 になる 2 つ。2 つまで）
    pub cancelled: Vec<String>,
}

/// 両辺 l, r（座標・パラメータは文字のまま）の差を厳密の道でまとめる（文書 22 の RC4・D4。仕事の上限は RD9 と同じ）。
/// 差が 0（本当の恒等式）・厳密の道に無い関数・仕事が多すぎる・エンジンの式に戻せないなら None
pub(crate) fn combined_difference(l: &Expr, r: &Expr, params: &Params) -> Option<Combined> {
    combine_exactly(l, r, params, false)
}

/// 陽関数の右辺 f（座標・パラメータは文字のまま）を厳密の道でまとめる（文書 22 の RC16）。[`combined_difference`] の f − 0 と同じだが、
/// まとめた値が 0（(10²⁰ + x) − 10²⁰ − x。f64 では −x になる）なら、式 0 を返す
pub(crate) fn combined_value(f: &Expr, params: &Params) -> Option<Combined> {
    combine_exactly(f, &Expr::Num(0.0), params, true)
}

/// エンジンの式に書き戻せる形か（[`crate::exact::latex::to_engine`] は、入力の名前の無い関数（場合分けの Piece・定義域の Guard）を書けない。
/// 10²⁰ + floor(x) − 10²⁰ などの厳密の形に出る。文書 22 の RC16）
fn engine_writable(t: &crate::exact::term::Term) -> bool {
    use crate::exact::term::Term;
    match t {
        Term::Num(_) | Term::Atom(_) | Term::Sym(_) => true,
        Term::Pow(a, b) => engine_writable(a) && engine_writable(b),
        Term::Fn(f, args) => !f.names().is_empty() && args.iter().all(engine_writable),
        Term::Add(v) | Term::Mul(v) | Term::Tuple(v) | Term::List(v) | Term::Matrix(_, _, v) => v.iter().all(engine_writable),
    }
}

/// 下の桁が丸まった 2⁵³ 以上の整数を、項の係数に持つか
fn has_rounded_integer(e: &Expr) -> bool {
    match e {
        Expr::Num(v) => v.fract() == 0.0 && crate::value::rounded(*v),
        Expr::Neg(a) => has_rounded_integer(a),
        Expr::Bin(_, a, b) => has_rounded_integer(a) || has_rounded_integer(b),
        _ => false,
    }
}

/// [`combined_difference`]・[`combined_value`]。`zero_ok` が偽なら、差が 0 のとき None
fn combine_exactly(l: &Expr, r: &Expr, params: &Params, zero_ok: bool) -> Option<Combined> {
    use crate::exact::term::{self, Term};
    let defs = crate::expand::current_defs();
    let mut parts = Vec::new();
    additive_terms(l, 1.0, &mut parts);
    additive_terms(r, -1.0, &mut parts);
    // 丸まった大きな係数（畳んだ $\binom{70}{35}$）は、厳密の道で足しても正しい差にならない
    if parts.iter().any(|(_, e)| has_rounded_integer(e)) {
        return None;
    }
    let (found, _) = crate::exact::with_work_limit(RECHECK_WORK, || {
        let mut c = crate::exact::convert::Converter::new(&defs, params);
        c.keep_params = true;
        let tl = c.term(l).ok()?;
        let tr = c.term(r).ok()?;
        let diff = term::sub(tl, tr);
        // 打ち消し合った項: 符号を付けた項の厳密の形の和が 0 になる 2 つ
        let signed: Vec<Option<Term>> =
            parts.iter().map(|(s, e)| c.term(e).ok().map(|t| if *s < 0.0 { term::neg(t) } else { t })).collect();
        let mut pairs = Vec::new();
        for i in 0..signed.len() {
            for j in i + 1..signed.len() {
                if let (Some(a), Some(b)) = (&signed[i], &signed[j]) {
                    if !a.is_zero() && term::add(vec![a.clone(), b.clone()]).is_zero() {
                        pairs.push(i);
                    }
                }
            }
        }
        Some((diff, pairs, c.decimal))
    });
    let (diff, pairs, decimal) = found?;
    let zero = diff.is_zero();
    if (zero && !zero_ok) || !engine_writable(&diff) {
        return None;
    }
    let expr = if zero {
        Expr::Num(0.0)
    } else {
        let expr = crate::parser::parse(&crate::exact::latex::to_engine(&diff)).ok()?;
        crate::expand::expand(&expr, params).ok()?
    };
    let style = crate::exact::latex::Style { decimal, input: false };
    let mut cancelled: Vec<String> = Vec::new();
    for i in pairs {
        let t = crate::ellipsis::tex_of(parts[i].1);
        if !cancelled.contains(&t) && cancelled.len() < 2 {
            cancelled.push(t);
        }
    }
    Some(Combined { expr, tex: crate::exact::latex::to_latex(&diff, &style), cancelled })
}

/// 恒等式 l = r の、両辺が実数で定義される所で 0、ほかで NaN になる式（D8 の塗り）:
/// Guard(Guard(0·(l − r), 実数の印(l)), 実数の印(r))。実数の印 m(e) = 10⁻⁹(1 + |e|) − |Im e| は、虚部が丸めの程度なら 0 以上
fn domain_marker(l: &Expr, r: &Expr) -> Expr {
    let b = |e: Expr| Box::new(e);
    let mark = |e: &Expr| {
        let size = Expr::Bin(BinOp::Mul, b(Expr::Num(1e-9)), b(Expr::Bin(BinOp::Add, b(Expr::Num(1.0)), b(Expr::Call(Func::Abs, vec![e.clone()])))));
        Expr::Bin(BinOp::Sub, b(size), b(Expr::Call(Func::Abs, vec![Expr::Call(Func::Im, vec![e.clone()])])))
    };
    let zero = Expr::Bin(BinOp::Mul, b(Expr::Num(0.0)), b(Expr::Bin(BinOp::Sub, b(l.clone()), b(r.clone()))));
    Expr::Call(Func::Guard, vec![Expr::Call(Func::Guard, vec![zero, mark(l)]), mark(r)])
}

/// 恒等式の関係（`drop` の番号）を除いた鎖（展開する前）。鎖 a = b = c の真ん中の関係を除くと a = b と c … に分かれる
fn without_links(chains: &[Chain], links: &[Link], drop: &[usize]) -> Vec<Chain> {
    let mut out = Vec::new();
    for (i, chain) in chains.iter().enumerate() {
        if chain.rels.is_empty() {
            out.push(chain.clone());
            continue;
        }
        let dropped = |k: usize| drop.iter().any(|&d| links[d].item == i && links[d].k == k);
        let mut cur: Option<Chain> = None;
        for k in 0..chain.rels.len() {
            if dropped(k) {
                out.extend(cur.take());
                continue;
            }
            let c = cur.get_or_insert_with(|| Chain { exprs: vec![chain.exprs[k].clone()], rels: Vec::new(), pos: vec![chain.pos[k]] });
            c.rels.push(chain.rels[k]);
            c.exprs.push(chain.exprs[k + 1].clone());
            c.pos.push(chain.pos[k + 1]);
        }
        out.extend(cur);
    }
    out
}

/// 関係の記号の位置（式 `from` の始まりから、次の式 `next` の始まりの前までの、最後の空白でない文字）
fn rel_position(chars: &[char], from: usize, next: usize) -> usize {
    let mut e = next.min(chars.len());
    while e > from && chars[e - 1].is_whitespace() {
        e -= 1;
    }
    e.saturating_sub(1)
}

/// 鎖の式ごとの、書いた文字の範囲 [始まり, 終わり)（前後の空白・関係の記号・カンマを除く）
fn expr_spans(chars: &[char], chains: &[Chain]) -> Vec<Vec<(usize, usize)>> {
    let trim = |mut e: usize, lo: usize| {
        while e > lo && chars[e - 1].is_whitespace() {
            e -= 1;
        }
        e
    };
    chains
        .iter()
        .enumerate()
        .map(|(ci, c)| {
            let chain_end = match chains.get(ci + 1) {
                Some(next) => {
                    let e = trim(next.pos[0].min(chars.len()), 0);
                    if e > 0 && chars[e - 1] == ',' {
                        e - 1
                    } else {
                        e
                    }
                }
                None => chars.len(),
            };
            (0..c.exprs.len())
                .map(|k| {
                    let start = c.pos[k].min(chars.len());
                    let end = if k + 1 < c.exprs.len() {
                        let mut e = rel_position(chars, start, c.pos[k + 1]);
                        // 2 文字の関係 <=・>=
                        if e > start && chars[e] == '=' && matches!(chars[e - 1], '<' | '>' | '＜' | '＞') {
                            e -= 1;
                        }
                        e
                    } else {
                        chain_end
                    };
                    (start, trim(end.max(start), start))
                })
                .collect()
        })
        .collect()
}

/// 計算エンジンの名前 `w_3` を画面の字 w₃ に
fn subscripts(text: &str) -> String {
    let mut out = String::new();
    let mut low = false;
    for c in text.chars() {
        match c.to_digit(10) {
            Some(d) if low => out.push(['₀', '₁', '₂', '₃', '₄', '₅', '₆', '₇', '₈', '₉'][d as usize]),
            _ => {
                low = c == '_';
                if !low {
                    out.push(c);
                }
            }
        }
    }
    out
}

/// 有限個の点の集合の、点の全部（並べられなければ None）
pub(crate) fn finite_points(s: &crate::parser::SetE, params: &crate::eval::Params) -> Option<Vec<Vec<f64>>> {
    finite_points::points(s, params, 0)
}
