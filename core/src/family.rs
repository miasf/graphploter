//! 大きさが文字 $n$ の行列（行列族。文書 37 の LN2）の、式の一覧とのつなぎ。計算の芯は [`fieldnum::matrix_family`]。
//!
//! | 行 | 読み方 |
//! |---|---|
//! | `K_(n)=@matrixof(i,1,n;j,1,n)(max(i,j))` | 行列族の定義。n は決めなくてよい（`,n>=2` で大きさの仮定） |
//! | `T_(n)=K_(n)+2I_(n)`・`T_(n)=K_(n)M_(n)` | ほかの行列族の式で決めた行列族 |
//! | `@det K_(n)`・`@rank K_(n)`・`@tr K_(n)`・`K_(n)^(2)`・`K_(n)^(-1)` | n が文字のままの答え（使った規則を書く） |
//! | `@det K_(n)=(-1)^(n-1)n`・`K_(n)M_(n)=I_(n)`（`@forall(n∈ℕ)` を付けても） | 真か偽か。偽なら、違う n と値 |
//! | `K_5`・`@det K_200`・n がスライダーの `K_(n)` | 数の行列（20 次まで）か、正確な値に書き直して、今までの道へ |
//! | `{Pf}(K_(2n))`・`@tr{Lambda}^(k)K_(n)` | 外積代数の行（文書 40）。[`wedge`] が、外積代数の道より先に読む |
//!
//! - 入口は [`open`]（`textbook::open` の頭）。自分で答える行は `@family(番号)` に替え、[`row`] が文と絵、[`report`] が LaTeX の答えを出す
//! - 「どの n でも」と言うのは、証明のある規則で出たときだけ。小さい n の値から見つけた式は「推測」と書く
//! - 番号の $i$ は虚数単位にしない。外のスライダー $i,j$ も捕まえない（番号が優先）

use std::cell::RefCell;

use fieldnum::matrix_family::{self as core, closed::H, det::{self, Answer, Det}, field::{Atom, Table, F}, matrix::{self, Rank, Same}, num, var, Cmp, Env, C, I, J, K, M, P, S, T};
use fieldnum::multilinear::Rat;

use crate::eval::Params;
use crate::exact::{Outcome, Report};
use crate::expand::{pretty_name, screen_name};
use crate::functions::Func;
use crate::generic::Scan;
use crate::parser::{BinOp, Constant, Expr, Formula, Rel, Tok};
use crate::textbook::entries::{frame, NAME};

mod direct;
mod picture;
mod read;
mod rect;
mod say;
pub(crate) mod wedge;

use read::Family;

/// 数の行列に書き直す大きさの上限（`expand::linalg` の数の行列の上限）
const WRITTEN: i64 = 20;

/// 自分で答える行
#[derive(Debug, Clone, Default)]
pub(crate) struct Shown {
    pub kind: String,
    /// 行の下の説明（文字だけ）
    pub notes: Vec<String>,
    /// 答えの LaTeX と、その下の説明（LaTeX）
    pub latex: String,
    pub reasons: Vec<String>,
    /// 証明の無い推測か
    pub guess: bool,
    /// 定義の行なら、その名前
    pub defines: Option<String>,
    /// 使った定義とスライダー
    pub uses: Vec<String>,
    /// 絵にする行列族（成分の式と、成分の書き方）
    pub drawn: Option<picture::Drawn>,
}

thread_local! {
    static SHOWN: RefCell<Vec<(String, Shown)>> = const { RefCell::new(Vec::new()) };
}

fn remember(line: &str, s: Shown) -> String {
    let text = format!("{line}{s:?}");
    let n = text.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3));
    let key = format!("@family({})", n % 1_000_000_007);
    SHOWN.with(|x| x.borrow_mut().push((key.clone(), s)));
    key
}

pub(crate) fn shown(source: &str) -> Option<Shown> {
    source.starts_with("@family(").then(|| SHOWN.with(|s| s.borrow().iter().find(|x| x.0 == source.trim()).map(|x| x.1.clone()))).flatten()
}

/// 書き直した行（行の文と、使った定義）
type Lines = Option<(Vec<String>, Vec<String>)>;

/// 式の一覧の行 `src` と、これから読む行 `rows` の行列族を読む。返すのは書き直した定義の行（変わらなければ None）
pub(crate) fn open(lines: &[String], rows: &mut [String], params: &Params) -> Result<Lines, String> {
    // 外積の行（[`wedge::open`]）がもう答えたものは残す
    SHOWN.with(|s| s.borrow_mut().retain(|x| rows.iter().any(|r| r.trim() == x.0)));
    if !lines.iter().map(String::as_str).chain(rows.iter().map(String::as_str)).any(|l| l.contains(NAME)) {
        return Ok(None);
    }
    let mut all: Vec<String> = lines.iter().cloned().chain(rows.iter().map(|r| r.trim().to_string())).collect();
    // 名前の無い行列 `@det @matrixof(…)` に、隠れた名前を付ける
    let named: Vec<Option<String>> = {
        let mut hidden = Vec::new();
        let named = all.iter().map(|l| read::hidden(l, params, &mut hidden)).collect();
        all.extend(hidden);
        named
    };
    let book = read::Book::new(&all, params);
    if book.families.is_empty() {
        return Ok(None);
    }
    let mut used = Vec::new();
    for (k, r) in rows.iter_mut().enumerate() {
        let own = named.get(lines.len() + k).cloned().flatten();
        if let Some(t) = line(&book, own.as_deref().unwrap_or(r.trim()), true, &mut used)?.filter(|t| own.is_none() || !read::is_hidden(t)) {
            *r = t;
        }
    }
    let out = lines
        .iter()
        .zip(&named)
        .map(|(l, own)| line(&book, own.as_deref().unwrap_or(l), false, &mut Vec::new()).ok().flatten().filter(|t| own.is_none() || !read::is_hidden(t)).unwrap_or_else(|| l.clone()))
        .collect();
    Ok(Some((out, used)))
}

/// 行 1 つを読む。`own` なら、これから描く行（自分で答えてよい）
fn line(book: &read::Book, l: &str, own: bool, used: &mut Vec<String>) -> Result<Option<String>, String> {
    if let Some(f) = book.families.iter().find(|f| f.line == l) {
        if own {
            return Ok(Some(remember(l, definition(book, f))));
        }
        return Ok(f.plain.clone());
    }
    if !book.mentions(l) {
        return Ok(None);
    }
    let mut text = l.to_string();
    let numbered = match book.numbered(&text, own, used) {
        // 途中で区切った大きい行列式: 誤りではなく、続きの頼みで進む
        Err(e) if own && e.starts_with(read::WAITING) => {
            return Ok(Some(remember(l, Shown { kind: e, uses: used.clone(), ..Default::default() })));
        }
        other => other?,
    };
    if let Some(t) = numbered {
        // 大きすぎて書き並べない行列 1 つだけの行
        if let read::Numbered::Alone(f, sizes) = t {
            return Ok(Some(remember(l, alone(f, sizes, book))));
        }
        if let read::Numbered::Text(t) = t {
            text = t;
        }
    }
    if let Some(t) = say::sequence(book, &text) {
        used.extend(book.names_in(&text));
        return Ok(Some(t));
    }
    // ほかの名前を決める行 `a_(n)=…`・`f(n)=…`・`c=…` は、等式の主張ではない（番号の文字はその行のもの）
    if own && book.mentions(&text) && book.bound(&text).is_none() {
        // 大きさの文字が 2 つの B_{m,n}
        if let Some(s) = rect::answer(book, &text) {
            return Ok(Some(remember(l, s?)));
        }
        if let Some(s) = say::answer(book, &text) {
            return Ok(Some(remember(l, s?)));
        }
    }
    Ok((text != l).then_some(text))
}

fn definition(book: &read::Book, f: &Family) -> Shown {
    let mut s = Shown { defines: Some(f.name.clone()), uses: book.names_in(&f.line), ..Default::default() };
    let size = f.size_texts().join(" × ");
    s.kind = if f.sizes.len() == 1 { format!("{size} 次の正方行列") } else { format!("{size} の行列") };
    if let Some(k) = f.least.filter(|k| *k > 1) {
        s.notes.push(format!("{} ≧ {k} とします", f.sizes.join(" × ")));
    }
    s.drawn = Some(picture::Drawn { entry: f.entry.clone(), sizes: f.sizes.iter().zip(&f.scale).map(|(v, (a, b))| book.size(v).map(|k| a * k + b)).collect(), letters: f.drawn_letters(), from: 1 });
    s
}

fn alone(f: &Family, sizes: Vec<i64>, book: &read::Book) -> Shown {
    let text = sizes.iter().map(ToString::to_string).collect::<Vec<_>>().join("×");
    let mut uses = vec![f.name.clone()];
    uses.extend(f.sizes.iter().filter(|v| book.size(v).is_some()).cloned());
    let text = if sizes.len() == 1 { format!("{text}×{text}") } else { text };
    Shown {
        kind: format!("{text} の行列"),
        notes: vec![format!("成分は色で描きます。det・rank・tr は、この大きさでも正確に計算します")],
        uses,
        drawn: Some(picture::Drawn { entry: f.entry.clone(), sizes: sizes.into_iter().map(Some).collect(), letters: f.drawn_letters(), from: 1 }),
        ..Default::default()
    }
}

/// 行の文と絵
pub(crate) fn row(row: &crate::views::Row) -> Result<crate::views::Shaped, String> {
    let Some(s) = shown(row.source) else { return Ok(crate::views::Shaped::No) };
    let (params, defs): (Vec<String>, Vec<String>) = s.uses.iter().cloned().partition(|n| crate::expand::is_slider(n));
    crate::expand::note_params(&params);
    defs.iter().for_each(|n| crate::expand::note_used(n));
    let mut scene = crate::scene::Scene::new(s.kind.clone());
    if let Some(name) = &s.defines {
        crate::expand::mark_def_line(name, Some(s.kind.clone()));
    }
    s.notes.iter().for_each(|n| scene.note(n.clone()));
    if let Some(d) = &s.drawn {
        picture::draw(row, d, &mut scene);
    }
    Ok(crate::views::Shaped::Scene(scene))
}

/// 厳密値の欄
pub(crate) fn report(source: &str) -> Option<Report> {
    let s = shown(source)?;
    if s.latex.is_empty() {
        return Some(Report::new(Outcome::NotFound("答えは式の下に書きました".into())));
    }
    let term = crate::exact::term::Term::Sym(s.latex.clone());
    let mut rep = Report::new(if s.guess { Outcome::Guess(term) } else { Outcome::Found(term) });
    rep.input_latex = s.latex.clone();
    // 漸化式 D_n = … は、頭に = を付けない
    rep.equation = s.latex.starts_with("D_");
    rep.latex = s.latex;
    rep.notes = s.reasons;
    Some(rep)
}
