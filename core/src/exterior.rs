//! 外積代数の行（文書 40 の EA1・EA2）: $e_1\wedge e_2$・$(\Lambda^2T)(\xi)$・$\dim\Lambda^kV$・$\bar f(u\wedge v)$・$T(V)/I$ と、その等式・所属。
//!
//! 計算は全部 `fieldnum::exterior`（並べ替えの符号・$\wedge$・誘導写像・商）。ここは式の文と型の橋渡しだけをする。
//!
//! - 入口は [`open`]（`generic::open` の頭。性質だけで決めた写像 [`crate::axioms`] の次）。外積の字が 1 つも無ければ、字の並びだけ見てすぐ帰る
//! - `∧` をどう読むかは、両側の値の型で決める（文書 40 の D3。[`read`]）。外積でなければ、行の文を 1 字も変えずに今までの道へ渡す:
//!   命題 `p∧q`・条件 `x>0∧y>0`・束・0 と 1 の値・微分形式・集合族の ⋀
//! - 数のベクトルどうしの `u∧v`（平面で数・空間で 3 成分。[`crate::forms`]）の値と図は変えない（D5）。行の下に、外積の形を 1 行足すだけ
//! - 外積の行は `@exterior(番号)` に替え、`views/exterior.rs` が答え（[`shown`]）を描く。答えが数・ベクトル・有限集合なら、その文に
//!   書き直して今までの道に渡す（ほかの行から使え、図・スライダー・表もそのまま動く）
//! - テストは `core/tests/exterior_algebra.rs`
//!
//! | ファイル | 中身 |
//! |---|---|
//! | [`scalar`] | 係数: 有理数か $\mathbb F_p$ の上の、文字の多項式 |
//! | [`value`] | 値の型（元・テンソル・類・写像・空間）と、型と次元をそろえる演算 |
//! | [`read`] | 式の一覧の定義と、式の読み |
//! | [`general`] | 次元・次数が文字のままの空間と、$\binom nk$・$2^n$ の等式 |
//! | [`graded`] | 次数が文字のままの等式 $\alpha\wedge\beta=(-1)^{pq}\beta\wedge\alpha$ |
//! | [`answer`] | 等式・所属・$\{a\mid\forall z\,\dots\}$ の答え |
//! | [`grades`] | 途中の次数（EA3）: 行列の値としての $\Lambda^kA$・$A^{[k]}$・$\operatorname{Pf}$・$\exists u,v,\ \xi=u\wedge v$・階数と小行列式 |
//! | [`exists`] | 条件つきの ∃ と、いくつかの外積の和 $\xi=u\wedge v+w\wedge z$ |
//! | [`subsets`] | 番号の組を動かす和 $\sum_S\det A_S\det B_S$ |
//! | [`symbolic`] | 決めていない文字のある行列の、逆行列と固有値 |
//! | [`picture`] | 図の中身（EA5）: 因子・係数・小行列式と、つかんだ値の書き戻し先 |
//! | [`say`] | 説明の字・LaTeX・計算エンジンの文 |
//! | [`clifford`] | クリフォード代数の積（EA6）: $v^2=g(v,v)$ の決まりの行がある一覧だけ |

use std::cell::RefCell;
use std::collections::BTreeSet;

use fieldnum::canonical::Ring;

use crate::eval::Params;
use crate::expand::screen_name;
use crate::generic::Scan;
use crate::parser::{Constant, Rel, Tok};

mod answer;
mod clifford;
mod exists;
mod general;
mod graded;
mod grades;
pub(crate) mod picture;
mod read;
mod say;
mod scalar;
mod subsets;
mod symbolic;
mod value;

use answer::Only;
use picture::Picture;
use read::{Def, Env, Reader, Sheet};
use say::Style;
use value::{Field, Got, Grade, Halt, How, Kind, Space, Value};

/// 式のままの塊を係数に持つ項 1 つ（係数は計算エンジンの文）
#[derive(Debug, Clone, Default)]
pub(crate) struct Part {
    pub plain: String,
    pub latex: String,
    pub coef: String,
}

/// 原点からの矢印（成分は計算エンジンの文。クリフォードの積で計算したベクトル）
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Arrows {
    pub items: Vec<String>,
}

/// 外積の行の答え
#[derive(Debug, Clone, Default)]
pub(crate) struct Shown {
    pub kind: String,
    pub notes: Vec<String>,
    /// 右下の式
    pub latex: Option<String>,
    /// 値の定義の行なら、その名前（種類の文の頭に付く）
    pub name: Option<String>,
    /// ほかの行と集まって 1 つを決める行（倍率 D・行き先 T(e_1)・積の決まり e）の、決めるもの
    pub part_of: Option<String>,
    /// 使ったスライダーと定義
    pub uses: Vec<String>,
    /// 決めていない文字（スライダーを足すボタン）
    pub add: Vec<String>,
    /// 式のままの塊のある元の項（描く所が係数を簡約する）
    pub parts: Vec<Part>,
    /// 式のままの塊のある等式の、0 になるはずの係数（名前と、計算エンジンの文）
    pub judge: Vec<(String, String)>,
    pub picture: Option<Picture>,
    pub arrows: Option<Arrows>,
    /// クリフォード代数の行か
    pub clifford: bool,
    /// ほかの行に渡す定義の文（行列の値になる `B={Lambda}^(2)A` の `B=⟦…⟧`）
    pub given: Option<String>,
}

thread_local! {
    static SHOWN: RefCell<Vec<(String, Shown)>> = const { RefCell::new(Vec::new()) };
    /// 今までの道に渡した行の文と、足す注・使った名前
    static NOTES: RefCell<Vec<(String, Vec<String>, Vec<String>)>> = const { RefCell::new(Vec::new()) };
    /// 今までの道に渡した行の文と、重ねる図
    static DRAWN: RefCell<Vec<(String, Picture)>> = const { RefCell::new(Vec::new()) };
    /// 外積の値だけの行（`D(T)`・`dim Λ^kV`）を書き直した文
    static VALUES: RefCell<BTreeSet<String>> = const { RefCell::new(BTreeSet::new()) };
    /// 前に読んだ式の一覧の答え
    static KNOWN: RefCell<Vec<(String, Vec<Fate>)>> = const { RefCell::new(Vec::new()) };
}

/// i, j, k の決まりだけで、四元数として読む一覧か（[`clifford`]）
pub(crate) fn reads_units(lines: &[String]) -> bool {
    clifford::supposed(&mut lines.iter().map(String::as_str))
}

/// 書き直した行 `@exterior(番号)` の答え
pub(crate) fn shown(source: &str) -> Option<Shown> {
    SHOWN.with(|s| s.borrow().iter().find(|x| x.0 == source.trim()).map(|x| x.1.clone()))
}

/// 今までの道で読んだ行に、外積としての読みを足す
pub(crate) fn explain(source: &str) {
    let found = NOTES.with(|n| n.borrow().iter().find(|x| x.0 == source.trim()).cloned());
    let Some((_, notes, uses)) = found else { return };
    notes.iter().for_each(|n| crate::expand::add_note(n));
    mark(&uses);
}

/// 今までの道で読んだ行に重ねる図
pub(crate) fn pictured(source: &str) -> Option<Picture> {
    DRAWN.with(|d| d.borrow().iter().find(|x| x.0 == source.trim()).map(|x| x.1.clone()))
}

/// 外積の値だけの行か。高さがその値の平面は、外積の図（平行六面体）を隠すので描かない。値は行に出す（`z=D(T)` と書いた行は描く）
pub(crate) fn only_value(source: &str) -> bool {
    VALUES.with(|v| v.borrow().contains(source.trim()))
}

/// 簡約した項（基底・係数の文・係数が和か）をつないだ字
pub(crate) fn joined_plain(terms: Vec<(String, String, bool)>) -> String {
    say::joined(Style::Plain, terms.into_iter())
}

pub(crate) fn joined_latex(terms: Vec<(String, String, bool)>) -> String {
    say::joined(Style::Latex, terms.into_iter())
}

/// 使った定義とスライダーを数える
pub(crate) fn mark(uses: &[String]) {
    let sliders: Vec<String> = uses.iter().filter(|n| crate::expand::is_slider(n)).cloned().collect();
    crate::expand::note_params(&sliders);
    uses.iter().filter(|n| !sliders.contains(n)).for_each(|n| crate::expand::note_used(n));
}

/// 行 1 つの行き先
#[derive(Debug, Clone)]
enum Fate {
    /// 外積の行でない
    Keep,
    /// 今までの道へ、この文で（足す注・使った名前）
    Pass(String, Vec<String>, Vec<String>),
    /// [`Fate::Pass`] と同じ。値の図に、外積の図を重ねる
    Drawn(String, Vec<String>, Vec<String>, Box<Picture>),
    /// 外積の行
    Mine(Box<Shown>),
    Fail(String),
}

/// 2 つの外積の元の内積 $\sum_Ix_Iy_I$（標準基底 $e_I$ が正規直交）を、係数の式の文に。`lines` は式の一覧の行。
/// 外積の元と読めない・次元の合わないものは None
pub(crate) fn paired(x: &str, y: &str, lines: &[String], params: &Params) -> Option<String> {
    let sheet = Sheet::new(prepared(lines), params);
    let (x, y) = (normal(x), normal(y));
    let (field, dim) = setting(&sheet, &x);
    let r = Reader::new(&sheet, field, dim);
    let read = |t: &str| match r.text(t, &Env::new()) {
        Ok(Value::Elem(e)) if !e.dual && field.p().is_none() && !e.is_degree(0) => Some(e),
        _ => None,
    };
    let (p, q) = (read(&x)?, read(&y)?);
    p.join(&q).ok()?;
    let mut out: Vec<String> = Vec::new();
    for (k, a) in &p.x.terms {
        let Some(b) = q.x.terms.get(k) else { continue };
        let (a, b) = (Style::Engine.coef(&r.s, a), Style::Engine.coef(&r.s, b));
        out.push(if a == b { format!("({a})^(2)") } else { format!("({a})*({b})") });
    }
    Some(if out.is_empty() { "0".into() } else { out.join("+") })
}

/// 外積代数だけの記号のある文か（次元・双対・空間の名前だけの行は、文書 37 の空間の行でもある）
pub(crate) fn strong(line: &str) -> bool {
    line.contains(['∧', '⊗']) || ["{Lambda}", "@wedgepow", "{ideal}", "{freealgebra}", "@gauss("].iter().any(|w| line.contains(w))
}

/// クリフォード代数の決まりの行がある一覧か（空間の行より先に、ここで読む）
pub(crate) fn clifford_page(src: &str, rows: &[String], params: &Params) -> bool {
    clifford::page(&src.lines().chain(rows.iter().map(String::as_str)).map(str::trim).collect::<Vec<_>>(), params)
}

/// 外積の行かもしれない文か（字の並びだけの、早い見分け）
fn maybe(line: &str) -> bool {
    line.contains(['∧', '⊗'])
        || line.contains("{Lambda}")
        || line.contains("@wedgepow")
        || line.contains(")^(T)")
        || line.contains("{ideal}")
        || line.contains("{freealgebra}")
        || line.contains("@gauss(")
        || line.contains("{Pf}")
        || line.contains("@rank") && line.contains(['⇔', '⇒'])
        || line.contains("{pf}")
        || line.contains("@dim ")
        || line.starts_with("@arrow")
        || line.contains("{vec_F}_")
        || line.contains("(ℤ/")
        || line.split_once('=').is_some_and(|(l, r)| l.trim().chars().count() == 1 && r.trim_start().starts_with(['ℝ', 'ℚ', 'ℂ']) && r.contains(['^', '×']))
        || wedges(line)
        || subsets::hint(line)
        || grades::pairing(line).starts_with("e^(") && (line.contains("({vec_e}_") || line.contains("@dot("))
        || line.contains(['≅'])
        || line.contains("^(∗)") || line.contains("^(**)")
        || line.contains("(e_") && line.contains(")=")
        || line.contains('e') && read::relation_row(&normal(line)).is_some()
}

/// 読みやすくした文: $e_i$ は太字の $\mathbf e_i$ と同じ名前に、番号の $i$ は虚数単位でなく文字に
fn normal(line: &str) -> String {
    let upright = (line.contains('⟂') && line.contains("@exists")).then(|| exists::upright_signs(line));
    let line = apart(upright.as_deref().unwrap_or(line).trim()).replace("e_(", "{vec_e}_(").replace("{vec_{vec_e}_(", "{vec_e}_(");
    // 太字の名前の数字の添字 {vec_e}_2 は {vec_e}_(2)（行の終わりにあると、字句の位置が文の外になる）
    let line = if line.contains("}_") { bracketed(&line) } else { line };
    if !line.contains('i') {
        return line;
    }
    let (arrow, body) = line.strip_prefix("@arrow").map_or(("", line.as_str()), |b| ("@arrow", b));
    let Some(s) = Scan::new(body) else { return line };
    let mut out = String::from(arrow);
    let mut from = 0;
    for k in 0..s.len_tokens() {
        if s.tok(k) == Some(&Tok::Const(Constant::I)) {
            out.push_str(&s.chars(from, s.start(k)));
            out.push_str("{i}");
            from = s.start(k) + 1;
        }
    }
    out.push_str(&s.chars(from, s.len()));
    out
}

/// 名前に続けて書いた基底 `Re_1`・`He_2` を、`R e_1`・`H e_2` に（関数の名前 Re・He と読まれないように。`He_2(x)` はエルミート多項式）
fn apart(line: &str) -> String {
    let c: Vec<char> = line.chars().collect();
    let mut out = String::new();
    let mut inside = false;
    for (k, x) in c.iter().enumerate() {
        inside = match x {
            '{' => true,
            '}' => false,
            _ => inside,
        };
        if *x == 'e' && !inside && c.get(k + 1) == Some(&'_') && k > 0 && c[k - 1].is_ascii_alphabetic() {
            let end = (k + 2..c.len()).find(|j| !c[*j].is_ascii_digit()).unwrap_or(c.len());
            if end == k + 2 && c.get(end) == Some(&'(') || end > k + 2 && c.get(end) != Some(&'(') {
                out.push(' ');
            }
        }
        out.push(*x);
    }
    out
}

fn bracketed(line: &str) -> String {
    let mut out = String::new();
    for (k, part) in line.split("}_").enumerate() {
        if k == 0 {
            out.push_str(part);
            continue;
        }
        let digits = part.len() - part.trim_start_matches(|c: char| c.is_ascii_digit()).len();
        // 書体の無い名前 {xi}_1 は、1 つの名前 xi1
        let bold = out.rsplit('{').next().is_some_and(|n| n.contains('_'));
        if digits > 0 && bold {
            out.push_str(&format!("}}_({}){}", &part[..digits], &part[digits..]));
        } else {
            out.push_str("}_");
            out.push_str(part);
        }
    }
    out
}

fn remember(line: &str, s: Shown) -> String {
    // 数字だけの番号（字にすると、スライダーの名前と読まれる）
    let text = format!("{line}{s:?}");
    let n = text.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3));
    let key = format!("@exterior({})", n % 1_000_000_007);
    SHOWN.with(|x| x.borrow_mut().push((key.clone(), s)));
    key
}

/// 名前を付けた空間 $V=\mathbb R^3$ を使う 2 つの書き方を、前からある形に: 双対 $V^\vee$ → $V^*$、宣言 $f:V\times V\to\mathbb R$（`@mapdecl(f;V,V;1)`）→ 大きさの数。
/// 書き直すものが無ければ None。V が空間として決まっていない宣言は、その行だけ誤り
pub(crate) fn named_spaces(src: &str, rows: &mut [String]) -> Result<Option<String>, String> {
    let named = |l: &str| l.trim().strip_prefix("@mapdecl(").and_then(|r| r.split(';').nth(1)).is_some_and(|a| a.contains(|c: char| c.is_ascii_uppercase()));
    let hit = |l: &str| l.contains("^(∨)") || named(l);
    if !src.lines().chain(rows.iter().map(String::as_str)).any(hit) {
        return Ok(None);
    }
    let all: Vec<String> = src.lines().chain(rows.iter().map(String::as_str)).map(|l| l.replace(' ', "")).collect();
    // 空間の名前と、右辺
    let space = |n: &str| all.iter().find_map(|l| l.strip_prefix(n)?.strip_prefix('=').filter(|r| r.starts_with(['ℝ', 'ℚ', 'ℂ']) || r.starts_with("{vec_F}_")).map(str::to_string));
    let size = |n: &str| -> Option<usize> {
        let r = space(n)?;
        let r = r.strip_prefix('ℝ')?;
        if r.is_empty() { Some(1) } else { r.strip_prefix("^(")?.strip_suffix(')')?.parse().ok() }
    };
    let read = |l: &str| -> Result<String, String> {
        let mut out = l.to_string();
        // V^∨・(ℝ³)^∨。空間でないものの ^∨ は、そのまま（今までどおりの誤り）
        for part in l.match_indices("^(∨)").map(|x| x.0).collect::<Vec<_>>().into_iter().rev() {
            let before = l[..part].trim_end();
            let name: String = before.chars().last().filter(char::is_ascii_uppercase).map(String::from).unwrap_or_default();
            let group = before.ends_with(')') && before.contains(['ℝ', 'ℚ', 'ℂ']);
            if group || !name.is_empty() && space(&name).is_some() {
                out.replace_range(part..part + "^(∨)".len(), "^(∗)");
            }
        }
        if named(l) {
            let parts: Vec<&str> = l.trim().trim_start_matches("@mapdecl(").trim_end_matches(')').split(';').collect();
            let [name, from, to] = parts[..] else { return Ok(out) };
            let sizes: Option<Vec<String>> = from.split(',').map(|n| if n.contains(|c: char| c.is_ascii_uppercase()) { size(n.trim()).map(|k| k.to_string()) } else { Some(n.into()) }).collect();
            let Some(sizes) = sizes else {
                return Err(format!("写像の宣言の {} を V=ℝ^3 のように空間として決めるか、宣言の後に「, x ↦ 式」を続けて書いてください（{name}: A → B, x ↦ x^2）", from.split(',').find(|n| n.contains(|c: char| c.is_ascii_uppercase()) && size(n.trim()).is_none()).unwrap_or(from)));
            };
            out = format!("@mapdecl({name};{};{to})", sizes.join(","));
        }
        Ok(out)
    };
    let before = rows.to_vec();
    // ほかの行の誤りは、その行を読むときに出る
    let out: Vec<String> = src.lines().filter_map(|l| if hit(l) { read(l).ok() } else { Some(l.to_string()) }).collect();
    for r in rows.iter_mut().filter(|r| hit(r)) {
        *r = read(r)?;
    }
    let out = out.join("\n");
    Ok((out != src || before != rows).then_some(out))
}

/// 式の一覧の行 `src`（改行区切り）と、これから読む行 `rows` の、外積の行を書き直す。返すのは書き直した `src`（変わらなければ None）
pub(crate) fn open(src: &str, rows: &mut [String], params: &Params) -> Result<Option<String>, String> {
    SHOWN.with(|s| s.borrow_mut().clear());
    NOTES.with(|s| s.borrow_mut().clear());
    VALUES.with(|s| s.borrow_mut().clear());
    DRAWN.with(|s| s.borrow_mut().clear());
    let wedges = src.lines().chain(rows.iter().map(String::as_str)).any(|l| maybe(l.trim()) || l.contains("(e_")) || src.contains('⟦') && rows.iter().any(|r| symbolic::hint(r));
    if !wedges && !src.lines().chain(rows.iter().map(String::as_str)).any(|l| clifford::hint(l.trim())) && !clifford::supposed(&mut src.lines().chain(rows.iter().map(String::as_str)).map(str::trim)) {
        return Ok(None);
    }
    let mut lines: Vec<String> = Vec::new();
    for l in src.lines().chain(rows.iter().map(String::as_str)).map(str::trim).filter(|l| !l.is_empty()) {
        if !lines.iter().any(|x| x == l) {
            lines.push(l.to_string());
        }
    }
    let fates = known(&lines, params, wedges);
    if fates.iter().all(|f| matches!(f, Fate::Keep)) {
        return Ok(None);
    }
    let fate = |l: &str| lines.iter().position(|x| x == l.trim()).map(|k| &fates[k]);
    let out: Vec<String> = src
        .lines()
        .filter_map(|l| match fate(l) {
            Some(Fate::Pass(t, ..) | Fate::Drawn(t, ..)) => Some(t.clone()),
            // 外積の元の名前は、今までの式の中では値にならない
            Some(Fate::Mine(s)) => s.given.clone(),
            _ => Some(l.to_string()),
        })
        .collect();
    for r in rows.iter_mut() {
        match fate(r) {
            Some(Fate::Pass(t, notes, uses)) => {
                NOTES.with(|n| n.borrow_mut().push((t.trim().into(), notes.clone(), uses.clone())));
                if t.trim() != r.trim() && !r.contains(['=', '<', '>', '≤', '≥', '≠']) {
                    VALUES.with(|v| v.borrow_mut().insert(t.trim().into()));
                }
                *r = t.clone();
            }
            Some(Fate::Drawn(t, notes, uses, p)) => {
                NOTES.with(|n| n.borrow_mut().push((t.trim().into(), notes.clone(), uses.clone())));
                DRAWN.with(|d| d.borrow_mut().push((t.trim().into(), (**p).clone())));
                *r = t.clone();
            }
            Some(Fate::Mine(s)) => *r = remember(r, (**s).clone()),
            Some(Fate::Fail(e)) => return Err(e.clone()),
            _ => {}
        }
    }
    Ok(Some(out.join("\n")))
}

/// 行の全部の行き先（同じ一覧・同じスライダーの値なら、前の答え）
fn known(lines: &[String], params: &Params, wedges: bool) -> Vec<Fate> {
    let names: Vec<_> = params.iter().map(|(n, v)| (n, v.re.to_bits(), v.im.to_bits())).collect::<BTreeSet<_>>().into_iter().collect();
    let key = crate::timing::digest(&[&lines, &names]);
    if let Some(f) = KNOWN.with(|k| k.borrow().iter().find(|x| x.0 == key).map(|x| x.1.clone())) {
        return f;
    }
    // クリフォード代数の決まりの行があれば、その積を使う行を先に。残りの行は、外積の行か今までの行
    let own = clifford::fates(lines, params).unwrap_or_default();
    let mut f = if wedges { fates(lines, params) } else { vec![Fate::Keep; lines.len()] };
    f.iter_mut().zip(own).for_each(|(f, o)| if let Some(o) = o { *f = if let Fate::Mine(s) = o { Fate::Mine(Box::new(Shown { clifford: true, ..*s })) } else { o } });
    KNOWN.with(|k| {
        let mut k = k.borrow_mut();
        if k.len() >= 16 {
            k.remove(0);
        }
        k.push((key, f.clone()));
    });
    f
}

/// 読みやすくした行の全部（[`normal`] と、双対の基底の書き直し）
fn prepared(lines: &[String]) -> Vec<String> {
    let dual = grades::dual_context(lines);
    lines.iter().map(|l| { let l = normal(&grades::pairing(l)); let l = dual.untailed(&l).unwrap_or(l); grades::rewritten(&l, dual.given(&l)).unwrap_or(l) }).collect()
}

fn fates(lines: &[String], params: &Params) -> Vec<Fate> {
    let sheet = Sheet { originals: lines.to_vec(), ..Sheet::new(prepared(lines), params) };
    let wedges = lines.iter().any(|l| l.contains('∧') || l.contains("{Lambda}")) || !read::rules(&sheet.lines).is_empty();
    let mut out = vec![Fate::Keep; lines.len()];
    // 外積の元を決めた名前。それを使う行も、外積の行
    let mut owned: BTreeSet<String> = BTreeSet::new();
    // ほかの行に行列として渡す名前（⇔ の行のほかは、今までの行列の道で読む）
    let mut matrices: BTreeSet<String> = BTreeSet::new();
    // そのうち、行か列が 1 つのもの（B^T B が成分 1 つの行列になり、今までの道ではトレース・階数を取れない）
    let mut thin: BTreeSet<String> = BTreeSet::new();
    let mut done = vec![false; lines.len()];
    let tables = lines.iter().any(|l| l.contains('⟦'));
    loop {
        let mut grew = false;
        for (k, line) in sheet.lines.iter().enumerate() {
            let scan = Scan::new(line);
            let names = scan.as_ref().map(Scan::names).unwrap_or_default();
            let mine = names.iter().any(|n| owned.contains(n));
            // e_i だけの行（ξ=2+e_1）は、外積の行がほかにあるときだけ
            let given = names.iter().any(|n| matches!(sheet.defs.get(n), Some(Def::Multiplier(..) | Def::Induced(..))));
            // 写像の値 T(e_1)・Te_1 の e_i も
            let mapped = names.iter().any(|n| matches!(sheet.defs.get(n), Some(Def::Function(p, _)) if p.len() == 1 || !sheet.spaces.is_empty()) || matches!(sheet.defs.get(n), Some(Def::Images(_))));
            let mine = mine || lines[k].contains(['⇔', '⇒']) && names.iter().any(|n| matrices.contains(n)) || ["@tr", "@rank"].iter().any(|o| lines[k].contains(o)) && names.iter().any(|n| thin.contains(n) && scan.as_ref().is_some_and(|s| s.uses(n).count() > 1));
            let dual = names.iter().any(|n| n == read::DUAL) || wedges && lines[k].contains("^(@gauss(");
            let basis = given || dual || (wedges || mapped) && names.iter().any(|n| (read::unit(n).is_some() || n == "vec_e") && !sheet.defs.contains_key(n) && !params.contains_key(n));
            if done[k] {
                continue;
            }
            if !(mine || basis || maybe(&lines[k])) {
                // 外積の印の無い逆行列・固有値の行は、決めていない文字のある行列のときだけ
                if tables && symbolic::hint(line) {
                    let r = Reader::new(&sheet, Field::R, None);
                    if let Some(s) = symbolic::alone(&r, line) {
                        out[k] = Fate::Mine(Box::new(Shown { uses: used(&r, line, &s.uses), ..s }));
                    }
                    done[k] = true;
                }
                continue;
            }
            if named_space(&lines[k]) && !lines.iter().enumerate().any(|(j, l)| j != k && maybe(l) && !named_space(l)) {
                continue;
            }
            let fate = one(&sheet, k, &lines[k], mine);
            if matches!(fate, Fate::Keep) && !mine {
                continue;
            }
            done[k] = true;
            if let Fate::Mine(s) = &fate {
                if let Some(n) = &s.name {
                    if s.given.as_ref().is_some_and(|g| !g.contains(';') || !g.contains(',')) {
                        thin.insert(n.clone());
                    }
                    grew |= if s.given.is_some() { matrices.insert(n.clone()) } else { owned.insert(n.clone()) };
                }
            }
            out[k] = fate;
        }
        if !grew {
            break;
        }
    }
    out
}

/// 次元の決まった数の空間の名前 `A=ℝ^(4)`。外積の行が無ければ、今までの集合の名前
fn named_space(line: &str) -> bool {
    let digits = |t: &str| t.trim().chars().all(|c| c.is_ascii_digit() || matches!(c, '(' | ')' | ' '));
    line.split_once('=').is_some_and(|(_, r)| r.trim().strip_prefix(['ℝ', 'ℚ', 'ℂ']).and_then(|r| r.strip_prefix('^')).is_some_and(digits))
}

/// 行が行き着く名前
fn reach(sheet: &Sheet, text: &str) -> BTreeSet<String> {
    let mut seen = BTreeSet::new();
    let mut next = Scan::new(text).map(|s| s.names()).unwrap_or_default();
    while let Some(n) = next.pop() {
        if !seen.insert(n.clone()) {
            continue;
        }
        let bodies: Vec<&String> = match sheet.defs.get(&n) {
            Some(Def::Value(b) | Def::Function(_, b) | Def::Sequence(_, b) | Def::Induced(_, b) | Def::Multiplier(_, b)) => vec![b],
            Some(Def::Images(v)) => v.values().collect(),
            _ => Vec::new(),
        };
        next.extend(bodies.into_iter().filter_map(|b| Scan::new(b)).flat_map(|s| s.names()));
    }
    seen
}

/// 行を読む体と、$e_i$ の空間の次元
fn setting(sheet: &Sheet, line: &str) -> (Field, Option<usize>) {
    let spaces: Vec<(String, Space)> = sheet
        .spaces
        .iter()
        .filter_map(|n| {
            let Some(Def::Value(text)) = sheet.defs.get(n) else { return None };
            match Reader::new(sheet, Field::R, None).text(text, &Env::new()) {
                Ok(Value::Space(s)) => Some((n.clone(), s)),
                _ => None,
            }
        })
        .collect();
    let used = reach(sheet, line);
    let near: Vec<&Space> = spaces.iter().filter(|s| used.contains(&s.0)).map(|s| &s.1).collect();
    let all: Vec<&Space> = spaces.iter().map(|s| &s.1).collect();
    let common = |v: &[&Space]| -> Option<(Field, Option<usize>)> {
        let first = v.first()?;
        v.iter().all(|s| s.field == first.field).then(|| (first.field, v.iter().all(|s| s.n == first.n).then_some(first.n)))
    };
    // 行の中に書いた 𝔽_p
    if let Some(at) = line.find("{vec_F}_").map(|at| at + "{vec_F}_".len()) {
        let p: String = line[at..].trim_start_matches('(').chars().take_while(char::is_ascii_digit).collect();
        if let Some(p) = p.parse().ok().filter(|p| fieldnum::canonical::is_prime(*p)) {
            return (Field::P(p), None);
        }
    }
    common(&near).or_else(|| common(&all)).unwrap_or((Field::R, None))
}

/// 数のベクトルの `u∧v` だけでできていて、今までの道で値になる行か
fn numeric(sheet: &Sheet, line: &str, field: Field) -> bool {
    if field.p().is_some() || line.contains(['⊗', '…']) || ["{Lambda}", "@wedgepow", "@gauss", "conj(", "_f}", "@forall", "∧∧"].iter().any(|w| line.contains(w)) || wedges(line) {
        return false;
    }
    let names = Scan::new(line).map(|s| s.names()).unwrap_or_default();
    if names.iter().any(|n| n == read::DUAL) {
        return false;
    }
    if names.iter().any(|n| (read::unit(n).is_some() || n == "vec_e") && !sheet.defs.contains_key(n) || matches!(sheet.defs.get(n), Some(Def::Induced(..)))) {
        return false;
    }
    let lines: Vec<&str> = sheet.lines.iter().map(String::as_str).collect();
    crate::forms::numeric_wedge(line, &lines, sheet.params)
}

fn one(sheet: &Sheet, k: usize, original: &str, mine: bool) -> Fate {
    let line = &sheet.lines[k];
    let (field, dim) = setting(sheet, line);
    let first = read_row(sheet, line, original, mine, field, dim);
    if !matches!(first, Fate::Fail(_)) || dim.is_none() {
        return first;
    }
    // 空間の行が、この行と関係の無い次元だったとき: 次元を外して読む。ただし、書いた空間に無い e_i は誤りのまま（所属の文は、無いことが答え）
    let near = reach(sheet, line).iter().any(|n| sheet.spaces.contains(n));
    let outside = near || sheet.spaces.len() == 1 && line_needs(sheet, line, dim);
    match read_row(sheet, line, original, mine, field, None) {
        Fate::Fail(_) | Fate::Keep => first,
        _ if outside && !line.contains(['∈', '∉']) => first,
        other => other,
    }
}

/// 行の e_i の番号が、決めた次元を超えるか
fn line_needs(sheet: &Sheet, line: &str, dim: Option<usize>) -> bool {
    let top = reach(sheet, line).iter().filter(|n| !sheet.defs.contains_key(*n)).filter_map(|n| read::unit(n)).max();
    top.zip(dim).is_some_and(|(k, n)| k > n)
}

fn read_row(sheet: &Sheet, line: &str, original: &str, mine: bool, field: Field, dim: Option<usize>) -> Fate {
    let r = Reader::new(sheet, field, dim);
    r.sure.set(mine);
    r.identity.set(["@det", "@tr", "@rank", "{Lambda}"].iter().any(|w| line.contains(w)));
    // 途中で誤りになっても、字の並びだけで外積の行と分かるもの
    let signs = line.contains(['∧', '⊗']) || line.contains("{Lambda}") || line.contains("@wedgepow");
    let free = |n: &String| !sheet.defs.contains_key(n) && !sheet.params.contains_key(n);
    let field = !sheet.defs.contains_key("vec_F") && (line.contains("={vec_F}_") || line.contains("= {vec_F}_") || line.contains("=(ℤ/"));
    let clear = field || signs && Scan::new(line).is_some_and(|s| s.names().iter().any(|n| (read::unit(n).is_some() || n == "vec_e") && free(n)));
    let read = row(&r, line, original);
    if matches!(read, Err(Halt::Not)) {
        if let Some(f) = substituted(&r, original) {
            return f;
        }
    }
    match read {
        Ok(f) => f,
        // ∀ で動くベクトルの等式は、成分の恒等式の段（`views/vector_claims.rs`）へ
        Err(_) if !mine && line.starts_with("@forall(") && crate::views::vector_claims::wedges(original, &sheet.originals.iter().map(String::as_str).collect::<Vec<_>>(), sheet.params) => Fate::Keep,
        Err(e @ (Halt::Say(_) | Halt::Big)) if clear || r.sure.get() || r.basis.get() && sheet.lines.iter().any(|l| l.contains('∧')) => Fate::Fail(e.text()),
        // 外積に付けた名前の大きさ |B|・内積 ⟨B,C⟩ は、数
        Err(Halt::Not) if mine && scalar(sheet, original).is_some() => scalar(sheet, original).map_or(Fate::Keep, |t| Fate::Pass(t, Vec::new(), used(&r, line, &[]))),
        Err(Halt::Not) if mine => Fate::Fail("外積代数の元を使ったこの書き方は、まだ読めません（∧・⊗・+・−・数の倍・Λ^k T・= が使えます）".into()),
        Err(_) => Fate::Keep,
    }
}

/// 外積の大きさ・内積だけでできた行を、数の式に直した文（外積の元の名前が残れば None）
fn scalar(sheet: &Sheet, line: &str) -> Option<String> {
    let lines: Vec<&str> = sheet.lines.iter().map(String::as_str).collect();
    let text = crate::forms::Book::new(lines, sheet.params).vectors(line).filter(|t| !t.contains('∧'))?;
    let bare = |n: &String| sheet.lines.iter().filter_map(|l| l.split_once('=')).all(|(h, r)| h.trim() != crate::views::written(n) || !r.contains('∧'));
    Scan::new(&text)?.names().iter().all(bare).then_some(text)
}

/// 使った名前（今の値で読んだスライダーと、たどった定義）
fn used(r: &Reader, line: &str, more: &[String]) -> Vec<String> {
    let mut out: BTreeSet<String> = r.used.borrow().clone();
    out.extend(more.iter().cloned());
    out.extend(reach(r.sheet, line).into_iter().filter(|n| r.sheet.defs.contains_key(n) || r.sheet.params.contains_key(n)));
    out.into_iter().filter(|n| r.sheet.defs.contains_key(n) || r.sheet.params.contains_key(n)).map(|n| n.trim_start_matches("bar_").to_string()).collect()
}

fn row(r: &Reader, line: &str, original: &str) -> Got<Fate> {
    if line.starts_with("@arrow") {
        return arrow(r, line);
    }
    let t = Scan::new(line).ok_or(Halt::Not)?;
    let n = t.len_tokens();
    let lines: Vec<&str> = r.sheet.lines.iter().map(String::as_str).collect();
    if line.contains('∧') && lines.iter().any(|l| l.contains('d')) && crate::forms::owns(line, &lines, r.sheet.params) {
        return mixed(r, &t);
    }
    if let Some(s) = symbolic::row(r, &t)? {
        return Ok(Fate::Mine(Box::new(Shown { uses: used(r, line, &s.uses), ..s })));
    }
    if let Some(s) = graded::statement(r, &t)? {
        return Ok(Fate::Mine(Box::new(Shown { uses: used(r, line, &s.uses), ..s })));
    }
    if let Some(s) = grades::statement(r, &t)? {
        return Ok(Fate::Mine(Box::new(Shown { uses: used(r, line, &s.uses), ..s })));
    }
    if let Some((text, notes)) = grades::written(r, original, true)? {
        return Ok(Fate::Pass(text, notes, used(r, line, &[])));
    }
    if read::rules(&r.sheet.lines).iter().any(|l| *l == line) {
        return relations(r, line);
    }
    if let Some((name, Def::Multiplier(letter, _))) = r.sheet.defs.iter().find(|(_, d)| matches!(d, Def::Multiplier(_, l) if l == line)) {
        return multiplier(r, line, &t, name, letter);
    }
    let own = read::definition(line).filter(|(name, _)| read::unit(name).is_none() || !matches!(r.sheet.defs.get(name), None | Some(Def::Images(_))));
    let own = own.filter(|(name, d)| same_definition(r.sheet.defs.get(name), d));
    let vectors = numeric(r.sheet, line, r.field);
    if let Some((name, def)) = own {
        return defined(r, line, original, &name, &def, vectors);
    }
    // 並べた元の所属 {e¹, e², e³}⊂V*
    if let (Some(Tok::Sym('⦃')), Some(close)) = (t.tok(0), t.close(0)) {
        if matches!(t.tok(close + 1), Some(Tok::Sym('⊂' | '⊆'))) && line.trim_end().ends_with("^(∗)") {
            let mut claims = Vec::new();
            for x in t.arguments(0, close) {
                let own = Scan::new(&format!("{x}∈{}", t.from(close + 2))).ok_or(Halt::Not)?;
                claims.extend(answer::claim(r, &own, 0, own.len_tokens(), &Env::new(), &mut Vec::new())?);
            }
            r.sure.set(true);
            let shown = answer::verdict(r, claims, "");
            return Ok(Fate::Mine(Box::new(Shown { uses: used(r, line, &shown.uses), ..shown })));
        }
    }
    // 性質の文: ∀・=・≠・∈・≅
    let relation = t.outside(|x| matches!(x, Tok::Rel(_) | Tok::Sym('≠' | '∈' | '∉' | '≅'))) || t.tok(0) == Some(&Tok::Op("forall".into()));
    if relation {
        if vectors {
            return Err(Halt::Not);
        }
        // ベクトルを使う座標の図の行 y=(u·v)x は、今までの道
        let coordinates = t.names().iter().any(|v| matches!(v.as_str(), "x" | "y" | "z") && !r.sheet.defs.contains_key(v) && !r.sheet.params.contains_key(v));
        let shown = statement(r, line, &t)?;
        if !r.sure.get() && (coordinates || !r.basis.get()) {
            return Err(Halt::Not);
        }
        let picture = picture::left(r, line, &t);
        return Ok(Fate::Mine(Box::new(Shown { uses: used(r, line, &shown.uses), picture, ..shown })));
    }
    // 名前の無い集合 {a ∣ ∀z …}
    if t.tok(0) == Some(&Tok::Sym('⦃')) && t.close(0) == Some(n - 1) {
        let (letter, found) = answer::only(r, &t, 0, n - 1)?;
        return if r.sure.get() { unique(r, line, None, &letter, found) } else { Err(Halt::Not) };
    }
    let v = r.range(&t, 0, n, &Env::new())?;
    result(r, line, original, None, &v, vectors)
}

/// 定義の表に入っている定義が、この行のものか（同じ名前を 2 行で決めた 2 行目は、等式）
fn same_definition(table: Option<&Def>, own: &Def) -> bool {
    match (table, own) {
        (Some(Def::Value(a)), Def::Value(b)) => a == b,
        (Some(Def::Function(p, a)), Def::Function(q, b)) => p == q && a == b,
        (Some(Def::Induced(p, a)), Def::Induced(q, b)) => p == q && a == b,
        (Some(Def::Sequence(p, a)), Def::Sequence(q, b)) => p == q && a == b,
        (Some(Def::Images(a)), Def::Images(b)) => b.iter().all(|(k, t)| a.get(k) == Some(t)),
        _ => false,
    }
}

/// 写像の矢印の行 `T: V→V, v↦Av`。ベクトルの写像なら、関数の定義 `T(v)=A v` と同じ
fn arrow(r: &Reader, line: &str) -> Got<Fate> {
    let (name, v, body) = read::arrow(line).ok_or(Halt::Not)?;
    // 定義域がベクトルの空間（ℝ² → ℝ²・V → V）のときだけ。数の関数 f: ℝ → ℝ は、今までの道
    let inside = line.split_once("∈").and_then(|(_, rest)| rest.split_once(")∧")).map(|x| x.0).ok_or(Halt::Not)?;
    let parts: Vec<&str> = inside.split('×').collect();
    let vector = |t: &str| r.sheet.spaces.iter().any(|s| t.trim() == s) || t.contains("ℝ^") || t.contains("{vec_F}");
    if parts.len() < 3 && !parts.iter().any(|p| vector(p)) {
        return Err(Halt::Not);
    }
    let m = r.linear(&name, r.dim).or_else(|_| r.linear(&name, None))?;
    let Some(a) = m.matrix() else { return Err(Halt::Not) };
    let (from, to) = (a.cols, a.rows.len());
    // 書いた空間の次元と合うか
    let sizes: Vec<usize> = parts.iter().map(|p| match r.sheet.defs.get(p.trim()) {
        Some(Def::Value(t)) => match r.text(t, &Env::new()) {
            Ok(Value::Space(s)) if s.kind == Kind::Base => s.n,
            _ => 1,
        },
        _ => match r.text(p, &Env::new()) {
            Ok(Value::Space(s)) => s.n,
            _ => 1,
        },
    }).collect();
    if sizes.iter().sum::<usize>() != from + to {
        return Ok(Fate::Fail(format!("{} の右辺は {from} 次元から {to} 次元への写像です。矢印の両側の空間の次元とそろえてください", screen_name(&name))));
    }
    let head = crate::views::written(&name);
    let notes = vec![format!("{from} 次元から {to} 次元への線型写像。行列は {}", Style::Plain.matrix(&r.s, a))];
    Ok(Fate::Pass(format!("{head}({})={}", crate::views::written(&v), body.trim()), notes, used(r, &body, &[])))
}

/// ベクトルと微分形式の ∧（文書 40 の D3）
fn mixed(r: &Reader, t: &Scan) -> Got<Fate> {
    let mut from = 0;
    let marks: Vec<usize> = (0..t.len_tokens()).filter(|k| t.tok(*k) == Some(&Tok::Sym('∧')) && t.around(*k).is_empty()).chain([t.len_tokens()]).collect();
    if marks.len() < 2 {
        return Err(Halt::Not);
    }
    for m in marks {
        if matches!(r.range(t, from, m, &Env::new()), Ok(Value::Elem(e)) if e.is_degree(1)) {
            return Ok(Fate::Fail("ベクトルと微分形式の ∧ はありません。形式にベクトルを入れるなら α(v)、形式に移すなら内積を書いてください".into()));
        }
        from = m + 1;
    }
    Err(Halt::Not)
}

/// 積の決まりの行 $e_i^2=0$・$e_je_i=-e_ie_j$
fn relations(r: &Reader, line: &str) -> Got<Fate> {
    let Some(d) = r.presented()? else { return Err(Halt::Not) };
    r.sure.set(true);
    let all = read::rules(&r.sheet.lines);
    let (rows, last) = (all.len(), all.last().is_some_and(|l| *l == line));
    let mut out = Shown { kind: format!("{} 個の文字 e₁, …, e{} の積の決まり", d.by.n, say::below(d.by.n)), part_of: Some("e".into()), uses: used(r, line, &[]), ..Shown::default() };
    if last {
        out.notes.push(if d.exterior {
            format!("この {rows} 行の決まりで、e_i e_j は外積 e_i∧e_j と同じ（外積代数。全部で {} 次元）", scalar::power(2, d.by.n))
        } else {
            let sizes: Vec<String> = (0..=4).map_while(|k| d.by.dimension(&r.s.ring.base, k, 300)).map(|n| n.to_string()).collect();
            format!("この {rows} 行だけでは、外積代数になりません（次数 0, 1, 2, … の次元が {}, …）。e_i²=0 と e_j e_i=−e_i e_j の 2 つがそろうと外積代数です", sizes.join(", "))
        });
    }
    Ok(Fate::Mine(Box::new(out)))
}

/// 等式・所属の行
fn statement(r: &Reader, line: &str, t: &Scan) -> Got<Shown> {
    let n = t.len_tokens();
    let own: BTreeSet<String> = r.every_index(line, &Env::new(), r.dim)?.first().map(|x| x.0.iter().map(|p| p.0.clone()).collect()).unwrap_or_default();
    let mut names = Vec::new();
    let mut claims = Vec::new();
    // 番号ごとに調べるとき、説明に書く両辺は、初めに合わなかった番号のもの
    let mut wrong = None;
    for (at, env) in r.every_index(line, &Env::new(), r.dim)? {
        names.clear();
        let one = answer::claim(r, t, 0, n, &env, &mut names)?;
        if wrong.is_none() && one.iter().any(|c| matches!(c, answer::Claim::Gaps(g) if g.iter().any(|x| !r.s.ring.is_zero(&x.1)))) {
            wrong = r.sides.borrow().clone();
        }
        if !at.is_empty() {
            // 番号ごとの答えに、番号を書く
            let place = at.iter().map(|(l, k)| format!("{} = {k}", screen_name(l))).collect::<Vec<_>>().join(", ");
            claims.extend(one.into_iter().map(|c| match c {
                answer::Claim::Gaps(g) => answer::Claim::Gaps(g.into_iter().map(|(n, c)| (format!("{place} のとき、{n}"), c)).collect()),
                answer::Claim::Fixed(v, w) => answer::Claim::Fixed(v, format!("{place} のとき、{w}")),
            }));
        } else {
            claims.extend(one);
        }
    }
    let mut scope = Vec::new();
    if !names.is_empty() {
        scope.push(format!("どの {} でも", names.join(", ")));
    }
    if !own.is_empty() {
        scope.push(format!("どの番号 {} でも", own.iter().map(|n| screen_name(n)).collect::<Vec<_>>().join(", ")));
    }
    if claims.iter().all(|c| matches!(c, answer::Claim::Fixed(true, _))) && !own.is_empty() {
        claims.clear();
    }
    if wrong.is_some() {
        r.sides.replace(wrong);
    }
    // 右の基底が、番号の小さい順に 1 度ずつ書いてあるか（e₂∧e₁ の倍率は、並べ直した値の係数とちがう）
    let written = |s: &Scan| {
        let unit = |k: usize| match s.tok(k) {
            Some(Tok::Var(n)) => read::unit(n),
            _ => None,
        };
        let units: Vec<usize> = (0..s.len_tokens()).filter_map(unit).collect();
        !units.is_empty() && units.windows(2).all(|w| w[0] < w[1])
    };
    r.scaled.set(own.is_empty() && line.rsplit('=').next().and_then(Scan::new).is_some_and(|s| written(&s)));
    let mut out = answer::verdict(r, claims, &scope.join("・"));
    out.notes.extend(r.said.take());
    out.notes.extend(symbolic::needed(r));
    if out.kind == "成り立つ（真）" && (line.contains("@tr") || subsets::hint(line)) && !line.contains("@rank") {
        out.kind.push_str(&grades::both_sides(r).unwrap_or_default());
    }
    if r.field.p().is_some() {
        out.notes.push(format!("係数は {} の元（{} を 0 とみなす）", r.field.plain(), r.field.p().unwrap_or(0)));
    }
    Ok(out)
}

/// ただ 1 つの元（$\Lambda^nT=c\cdot\mathrm{id}$ の c）
fn unique(r: &Reader, line: &str, name: Option<&str>, letter: &str, found: Only) -> Got<Fate> {
    let set = name.map_or("この集合".to_string(), screen_name);
    let uses = used(r, line, &[]);
    let l = screen_name(letter);
    match found {
        Only::One(c) => {
            let shown = Style::Plain.coef(&r.s, &c);
            let note = format!("条件を満たす {l} はただ 1 つ: {l} = {shown}。{set} = {{{shown}}}");
            if r.s.named(&[&c]).iter().all(|n| r.sheet.params.contains_key(n)) && r.field.p().is_none() {
                let body = format!("⦃{}⦄", Style::Engine.coef(&r.s, &c));
                let text = name.map_or(body.clone(), |n| format!("{}={body}", crate::views::written(n)));
                return Ok(Fate::Pass(text, vec![note], uses));
            }
            let latex = format!("\\left\\{{{}\\right\\}}", Style::Latex.coef(&r.s, &c));
            Ok(Fate::Mine(Box::new(Shown { kind: note, latex: Some(latex), name: name.map(Into::into), uses, ..Shown::default() })))
        }
        Only::Empty => Ok(Fate::Mine(Box::new(Shown { kind: format!("条件を満たす {l} はありません（{set} は空集合）"), latex: Some("\\emptyset".into()), name: name.map(Into::into), uses, ..Shown::default() }))),
        Only::All => Ok(Fate::Mine(Box::new(Shown { kind: format!("どの {l} も条件を満たします（{set} は {} の全体。1 つに決まりません）", r.field.plain()), name: name.map(Into::into), uses, ..Shown::default() }))),
    }
}

/// 倍率を決める行 $T(e_1)\wedge T(e_2)=D(T)\,e_1\wedge e_2$: $\det$ を書かずに、行列式ができる
fn multiplier(r: &Reader, line: &str, t: &Scan, name: &str, letter: &str) -> Got<Fate> {
    r.sure.set(true);
    let (d, l) = (screen_name(name), screen_name(letter));
    let mut out = Shown { uses: used(r, line, &[]), ..Shown::default() };
    let map = match r.sheet.defs.get(letter) {
        None if !r.sheet.params.contains_key(letter) => {
            out.part_of = Some(name.into());
            out.kind = format!("{d}({l}) の定義（写像か行列 {l} を決めると、倍率が決まります）");
            return Ok(Fate::Mine(Box::new(out)));
        }
        _ => match r.text(&crate::views::written(letter), &Env::new())? {
            Value::Map(m) => m,
            v => return value::say(format!("{l} は{}です。倍率を決める {d}({l}) の {l} は、写像か行列にしてください", v.what())),
        },
    };
    out.part_of = Some(name.into());
    let c = answer::multiplier(r, name, letter, line, &map)?;
    let shown = answer::value(r, &Value::Num(c.clone()))?;
    let zero = fieldnum::canonical::Ring::is_zero(&r.s.ring, &c);
    out.kind = format!("{d}({l}) の定義。{d}({l}) = {}{}", Style::Plain.coef(&r.s, &c), if zero { "（1 次従属なので 0）" } else { "" });
    out.latex = Some(format!("{}({})={}", crate::axioms::latex_name(name), crate::axioms::latex_name(letter), Style::Latex.coef(&r.s, &c)));
    out.add = shown.add;
    out.notes.push(format!("この式を満たす数がただ 1 つ決まります。ほかの行で {d}({l}) を数として使え、{d} にほかの写像・行列も渡せます"));
    if let (Some(now), false) = (r.s.at_sliders(&c, r.sheet.params).filter(|x| r.s.rational(x).is_some()), r.s.rational(&c).is_some()) {
        out.notes.push(format!("スライダーの今の値では {}", Style::Plain.coef(&r.s, &now)));
    }
    out.picture = picture::left(r, line, t);
    Ok(Fate::Mine(Box::new(out)))
}

/// ほかの式の中の $D(T)$・$\bar f(\xi)$・$\dim\Lambda^kV$ を、その値に替えた文
fn substituted(r: &Reader, original: &str) -> Option<Fate> {
    // Λ^kA は、行列の文に
    let (original, mut notes) = grades::written(r, original, false).ok()?.map_or((original.to_string(), Vec::new()), |(t, n)| (t, if n.is_empty() { vec![String::new()] } else { n }));
    let original = original.as_str();
    let t = Scan::new(original)?;
    let n = t.len_tokens();
    let (mut out, mut from, mut k, mut count) = (String::new(), 0, 0, 0);
    let pfaffian = |k: usize| matches!(t.tok(k), Some(Tok::Var(v)) if matches!(v.as_str(), "Pf" | "pf") && !r.sheet.defs.contains_key(v) && !r.sheet.params.contains_key(v));
    while k < n {
        let head = match t.tok(k) {
            Some(Tok::Var(v)) => t.tok(k + 1) == Some(&Tok::LParen) && matches!(r.sheet.defs.get(v), Some(Def::Multiplier(..) | Def::Induced(..))),
            Some(Tok::Op(o)) => o == "dim",
            _ => false,
        } || pfaffian(k) || read::barred(&t, k).is_some_and(|(f, next)| t.tok(next) == Some(&Tok::LParen) && r.sheet.defs.contains_key(&f));
        if head {
            let mut at = k;
            if let Ok(Value::Num(c)) = r.factor(&t, &mut at, n, &Env::new()) {
                // Pf(M(x)) のグラフは、座標の式として
                let known = |n: &String| r.sheet.params.contains_key(n) || pfaffian(k) && matches!(n.as_str(), "x" | "y" | "z");
                if r.s.named(&[&c]).iter().all(known) && r.field.p().is_none() {
                    out.push_str(&t.chars(from, t.start(k)));
                    out.push_str(&format!("({})", Style::Engine.coef(&r.s, &c)));
                    from = t.end(at - 1);
                    k = at;
                    count += 1;
                    continue;
                }
            }
        }
        k += 1;
    }
    out.push_str(&t.chars(from, t.len()));
    let changed = count > 0 || !notes.is_empty();
    notes.retain(|n| !n.is_empty());
    changed.then(|| Fate::Pass(out, notes, used(r, &r.sheet.lines.iter().find(|l| **l == normal(original)).cloned().unwrap_or(original.to_string()), &[])))
}

/// 定義の行
fn defined(r: &Reader, line: &str, original: &str, name: &str, def: &Def, vectors: bool) -> Got<Fate> {
    let bare = name.strip_prefix("bar_").unwrap_or(name);
    match def {
        Def::Value(body) => {
            let t = Scan::new(body).ok_or(Halt::Not)?;
            let n = t.len_tokens();
            if t.tok(0) == Some(&Tok::Sym('⦃')) && t.close(0) == Some(n - 1) {
                let (letter, found) = answer::only(r, &t, 0, n - 1)?;
                return if r.sure.get() { unique(r, line, Some(name), &letter, found) } else { Err(Halt::Not) };
            }
            // 決めた元の所属も書いた行 u=(1,1,0)∈V
            let v = r.range(&t, 0, n, &Env::new())?;
            result(r, line, original, Some(name), &v, vectors)
        }
        Def::Function(letters, body) => {
            // T(V)=⨁V^{⊗r}・Λ(V)=T(V)/I
            let [l] = letters.as_slice() else { return Err(Halt::Not) };
            let Some(Def::Value(space)) = r.sheet.defs.get(l) else {
                // V を決めていなくても、書き方から空間の定義と分かる
                return if body.contains("@bigoplus") || body.contains("/I") && body.contains("T(") {
                    r.sure.set(true);
                    value::say(format!("{} を V=ℝ^3 のように決めてください", screen_name(l)))
                } else {
                    Err(Halt::Not)
                };
            };
            let s = r.text(space, &Env::new())?;
            if !matches!(s, Value::Space(_) | Value::General(_)) {
                return Err(Halt::Not);
            }
            let v = r.text(body, &Env::from([(l.clone(), s)]))?;
            if !matches!(v, Value::Space(_) | Value::General(_)) {
                return Err(Halt::Not);
            }
            let mut s = answer::value(r, &v)?;
            s.kind = format!("{}({}) の定義。{}", say::name(name), screen_name(l), s.kind);
            s.uses = used(r, line, &s.uses);
            Ok(Fate::Mine(Box::new(s)))
        }
        Def::Induced(letters, body) => {
            r.sure.set(true);
            let k = letters.len();
            let from = r.sheet.defs.keys().find(|f| body.trim().starts_with(&format!("{}(", crate::views::written(f)))).cloned().unwrap_or_else(|| bare.to_string());
            let mut why = Halt::Not;
            for n in r.dim.map_or(vec![k.max(2), k + 1, k + 2, 1], |n| vec![n]) {
                let f = match r.multilinear(&from, letters, body, n) {
                    Ok(f) => f,
                    Err(e @ Halt::Say(_)) => {
                        why = e;
                        continue;
                    }
                    Err(e) => return Err(e),
                };
                let args = letters.iter().map(|l| screen_name(l)).collect::<Vec<_>>();
                let shown = if name.starts_with("bar_") { format!("{}̄", screen_name(bare)) } else { screen_name(name) };
                let uses = used(r, line, &[]);
                return Ok(match answer::flaw(r, &from, &f) {
                    Some(why) => Fate::Mine(Box::new(Shown { kind: format!("成り立たない（偽）。{why}"), uses, ..Shown::default() })),
                    None => {
                        let mut table: Vec<String> = Vec::new();
                        if f.scalar {
                            if let Some(t) = f.parts.get(&Vec::new()) {
                                table = t.terms.iter().filter(|(w, _)| w.windows(2).all(|p| p[0] < p[1])).map(|(w, c)| format!("{shown}({}) = {}", Style::Plain.basis(w, false), Style::Plain.coef(&r.s, c))).collect();
                            }
                        }
                        let mut notes = vec![format!("{} が交代な {k} 重線型写像なので、{} を満たす線型写像がただ 1 つ決まります", screen_name(&from), format_args!("{shown}({}) = {}({})", args.join("∧"), screen_name(&from), args.join(", ")))];
                        if !table.is_empty() && table.len() <= 6 {
                            notes.push(format!("基底での値: {}（ほかは 0。{n} 次元で）", table.join("、")));
                        }
                        Fate::Mine(Box::new(Shown { kind: format!("Λ{} からの線型写像 {shown} の定義", say::raised(k)), notes, part_of: (!name.starts_with("bar_")).then(|| name.into()), uses, ..Shown::default() }))
                    }
                });
            }
            Err(why)
        }
        // T(e_1)=… の行
        Def::Images(_) => {
            let m = r.linear(name, None)?;
            let Some(a) = m.matrix() else { return Err(Halt::Not) };
            let last = r.sheet.lines.iter().rfind(|l| matches!(read::definition(l), Some((n, Def::Images(_))) if n == name)).is_some_and(|l| l == line);
            let uses = used(r, line, &[]);
            let kind = format!("{} の、基本ベクトルの像", screen_name(name));
            if !last || a.rows.iter().flatten().any(|c| r.s.named(&[c]).iter().any(|n| !r.sheet.params.contains_key(n))) {
                return Ok(Fate::Mine(Box::new(Shown { kind, uses, part_of: Some(name.into()), ..Shown::default() })));
            }
            // 最後の行で、写像の定義 T(v)=A v にする
            let letter = if name == "v" { "u" } else { "v" };
            let text = format!("{}({letter})={}{letter}", crate::views::written(name), Style::Engine.matrix(&r.s, a));
            Ok(Fate::Pass(text, vec![format!("像を列に並べた行列 {} の線型写像", Style::Plain.matrix(&r.s, a))], uses))
        }
        Def::Sequence(..) | Def::Multiplier(..) | Def::Other => Err(Halt::Not),
    }
}

/// 値の行・値の定義の行
fn result(r: &Reader, line: &str, original: &str, name: Option<&str>, v: &Value, vectors: bool) -> Got<Fate> {
    let head = name.map_or(String::new(), |n| format!("{}=", crate::views::written(n)));
    let t = Scan::new(line).ok_or(Halt::Not)?;
    let named = |n: &Vec<String>| n.iter().all(|n| r.sheet.params.contains_key(n));
    let uses = used(r, line, &[]);
    // 図にする式の始まり（名前の行なら、右辺）
    let start = usize::from(t.tok(1) == Some(&Tok::Rel(Rel::Eq))) * 2;
    // 数のベクトルの u∧v: 値と図は今までのまま。外積の形を書き足す（D5）
    if vectors {
        let Value::Elem(e) = v else { return Err(Halt::Not) };
        if !e.is_degree(2) || t.outside(|x| matches!(x, Tok::Star | Tok::Slash)) {
            return Err(Halt::Not);
        }
        let shown = answer::value(r, v)?;
        let what = if e.dim == Some(3) { "3 成分は (e₂∧e₃, e₃∧e₁, e₁∧e₂) の係数の順（u×v と同じ）" } else { "式の中では、e₁∧e₂ の係数の数" };
        let mut notes = vec![format!("外積 {}。{what}", Style::Plain.elem(&r.s, e))];
        notes.extend(shown.notes);
        // 因子を書いていない和 u∧v+v∧a の、前からの値の絵は変えない
        let drawn = picture::of(r, line, &t, start, t.len_tokens()).filter(|p| !matches!(p, Picture::Block(b) if !b.written));
        return Ok(match drawn {
            Some(p) => Fate::Drawn(original.to_string(), notes, uses, Box::new(p)),
            None => Fate::Pass(original.to_string(), notes, uses),
        });
    }
    let mine = |r: &Reader, picture: Option<Picture>| -> Got<Fate> {
        let mut s = answer::value(r, v)?;
        s.uses = used(r, line, &s.uses);
        s.name = name.map(Into::into);
        s.notes.extend(r.said.take());
        if let (Some(_), Value::Map(m)) = (name, v) {
            s.given = grades::engine(r, m).filter(|_| m.grade != Grade::All).map(|t| format!("{head}{t}"));
        }
        s.picture = picture;
        Ok(Fate::Mine(Box::new(s)))
    };
    match v {
        Value::Num(c) => {
            // f(e_1,e_2)（V を決めた一覧の、ベクトル 2 本を受ける関数）
            let several = r.basis.get() && !r.sheet.spaces.is_empty() && t.names().iter().any(|n| matches!(r.sheet.defs.get(n), Some(Def::Function(p, _)) if p.len() > 1));
            if !r.sure.get() && !several && !line.contains("@dim") {
                return Err(Halt::Not);
            }
            // 座標の入った式は、今までの道のもの
            let names = r.s.named(&[c]);
            if names.iter().any(|n| matches!(n.as_str(), "x" | "y" | "z") && !r.sheet.params.contains_key(n)) {
                return Err(Halt::Not);
            }
            if !named(&names) || r.field.p().is_some() {
                return mine(r, None);
            }
            let note = format!("外積代数で計算した値: {}", Style::Plain.coef(&r.s, c));
            // 数だけの右辺 c=5 は、スライダーの行と読まれて定義の表に入らないので、1 次の行列式の形で渡す
            let text = Style::Engine.coef(&r.s, c);
            let text = if name.is_some() { format!("{head}@det ⟦{text}⟧") } else { text };
            let mut notes = if r.s.opaque(c) { Vec::new() } else { vec![note] };
            notes.extend(r.said.take());
            Ok(Fate::Pass(text, notes, uses))
        }
        Value::Elem(e) if e.is_degree(1) && !e.dual && !e.x.is_zero() => {
            let column = |t: &Scan, a: usize| t.tok(a) == Some(&Tok::LMat);
            let written = Scan::new(line.split_once('=').map_or(line, |x| x.1)).ok_or(Halt::Not)?;
            let transposed = name.is_some() && written.tok(0) == Some(&Tok::LParen) && line.trim_end().ends_with(")^(T)");
            let beside = name.is_some() && column(&written, 0) && r.sheet.lines.iter().any(|l| l.contains('∧'));
            if !(transposed || beside || r.sure.get() || r.basis.get()) {
                return Err(Halt::Not);
            }
            let coordinates = r.s.named(&e.x.terms.values().collect::<Vec<_>>()).iter().any(|n| matches!(n.as_str(), "x" | "y" | "z") && !r.sheet.params.contains_key(n));
            if coordinates && !r.sure.get() {
                return Err(Halt::Not);
            }
            let n = e.dim.unwrap_or_else(|| e.top().map_or(2, |k| (k + 1).max(2)));
            let items = e.components(&r.s, n);
            if r.field.p().is_some() || n > 3 && name.is_none() || !named(&r.s.named(&items.iter().collect::<Vec<_>>())) {
                return mine(r, None);
            }
            // 矢印・点として描け、ほかの行からも使える組に
            let text = format!("{head}({})", items.iter().map(|c| Style::Engine.coef(&r.s, c)).collect::<Vec<_>>().join(","));
            let note = if transposed { "縦のベクトルとして読みました".into() } else { format!("ベクトル {}", Style::Plain.elem(&r.s, e)) };
            Ok(Fate::Pass(text, if beside { Vec::new() } else { vec![note] }, uses))
        }
        Value::Elem(_) => {
            if !r.sure.get() && !r.basis.get() {
                return Err(Halt::Not);
            }
            mine(r, picture::of(r, line, &t, start, t.len_tokens()))
        }
        // 数のベクトルの u⊗v は、今までの 4 成分のベクトルのまま（⊗ の形を書き足す）
        Value::Ten(x) if !r.sure.get() && !r.basis.get() && r.field.p().is_none() => {
            let text = Style::Plain.ten(&r.s, x);
            Ok(Fate::Pass(original.to_string(), if text.chars().count() <= 160 { vec![format!("V⊗V の元 {text}（成分はこの順）")] } else { Vec::new() }, uses))
        }
        Value::Map(m) if m.grade == Grade::K(1) && !r.sure.get() => Err(Halt::Not),
        // ふつうの行列になる写像は、今までの行列の行に
        Value::Map(m) if m.grade == Grade::K(1) => match &m.how {
            How::Induced(a) | How::Table(a) if named(&r.s.named(&a.rows.iter().flatten().collect::<Vec<_>>())) && r.field.p().is_none() => Ok(Fate::Pass(format!("{head}{}", Style::Engine.matrix(&r.s, a)), Vec::new(), uses)),
            _ => mine(r, None),
        },
        Value::Space(s) => {
            // 平面・空間の全体 ℝ²・ℝ³ は、今までどおり描ける
            // 剰余の組 (ℤ/2ℤ)² も、2 次元までは前からトーラスの上の点として描ける
            let drawn = if matches!(s.field, Field::P(_)) { s.n <= 2 && line.contains('ℤ') } else { s.n <= 3 };
            if s.kind == Kind::Base && drawn && !s.dual {
                return Err(Halt::Not);
            }
            mine(r, None)
        }
        Value::Map(m) if m.grade != Grade::All => mine(r, picture::of(r, line, &t, start, t.len_tokens())),
        _ => mine(r, None),
    }
}

/// 計算エンジンの文を、札の字に
fn pretty(text: &str) -> String {
    let Some(s) = Scan::new(text) else { return text.into() };
    let name = |v: &str| {
        let base = v.trim_end_matches(|c: char| c.is_ascii_digit());
        v[base.len()..].parse().map_or_else(|_| screen_name(v), |k| format!("{}{}", screen_name(base), say::below(k)))
    };
    (0..s.len_tokens()).map(|k| if let Some(Tok::Var(v)) = s.tok(k) { name(v) } else { s.chars(s.start(k), s.end(k)) }).collect()
}

/// 番号で重ねた ⋀（画面は ⋂ と同じ `@bigcap` で送る）があるか。中身が区間の形 `(a,b)` だけなら、区間の共通部分（検算 qa6）
fn wedges(line: &str) -> bool {
    use crate::views::set_of_sets::{matching, outside};
    line.match_indices("@bigcap(").any(|(k, m)| {
        let head = &line[k + m.len() - 1..];
        let Some(body) = matching(head).map(|e| head[e + 1..].trim_start()) else { return true };
        let interval = body.starts_with('(') && matching(body).is_some_and(|e| outside(&body[1..e], |c| c == ',').len() == 1 && !body[1..e].contains('_'));
        !interval && !beside_pair(body)
    })
}

/// `B_(k)=(1,2)`・`B_(k)⊆(0,3)` のように、番号の付いた名前 1 つを重ねたものを区間（2 つの数の組）と比べる文か。
/// 2 つ以上のベクトルの ⋀ の値は組にならないので、組との比べは集合の共通部分のほう
fn beside_pair(body: &str) -> bool {
    use crate::views::set_of_sets::{matching, outside};
    let Some(s) = Scan::new(body) else { return false };
    if !matches!(s.tok(0), Some(Tok::Var(_))) || s.tok(1) != Some(&Tok::Sub) || s.tok(2) != Some(&Tok::LParen) {
        return false;
    }
    let Some(end) = s.close(2) else { return false };
    let rest = s.chars(s.end(end), s.end(s.len_tokens() - 1));
    let Some(right) = rest.trim().strip_prefix(['=', '⊆', '⊂', '⊇', '⊃', '≠']).map(str::trim) else { return false };
    right.starts_with('(') && matching(right) == Some(right.len() - 1) && outside(&right[1..right.len() - 1], |c| c == ',').len() == 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_of_indices_are_not_the_imaginary_unit() {
        assert_eq!(normal("e_(i)∧e_(j)=0"), "{vec_e}_({i})∧{vec_e}_(j)=0");
        assert_eq!(normal("{vec_e}_(i)"), "{vec_e}_({i})");
        assert_eq!(normal("@bigcap(i; 1<=i<=3) v_(i)"), "@bigcap({i}; 1<={i}<=3) v_({i})");
        assert_eq!(normal("{xi}∧{xi}"), "{xi}∧{xi}");
        assert_eq!(normal("{vec_e}_1∧{vec_u}_12"), "{vec_e}_(1)∧{vec_u}_(12)");
        assert_eq!(normal("{xi}_1∧{xi}_2"), "{xi}_1∧{xi}_2");
        assert_eq!(normal("Re_1∧Re_2"), "R e_1∧R e_2");
        assert_eq!(normal("He_2(x)"), "He_2(x)");
    }

    #[test]
    fn other_rows_are_left_alone() {
        for l in ["y=x^(2)", "x^(2)+y^(2)=1", "u=(1,2)", "f(x)=e^(x)"] {
            assert!(!maybe(l), "{l}");
        }
        let params = Params::new();
        let lines: Vec<String> = ["p∧q", "x>0∧y>0", "A=⦃(x,y)∣(x>0)∧(y>0)⦄", "K=(⦃0,1⦄,∧,∨,¬,0,1)", "1∧0"].iter().map(|s| s.to_string()).collect();
        for (l, f) in lines.iter().zip(fates(&lines, &params)) {
            assert!(matches!(f, Fate::Keep), "{l}: {f:?}");
        }
    }
}
