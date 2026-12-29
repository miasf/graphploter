//! 代数的位相の行: 基本群・ホモロジー群・オイラー標数と、同相・ホモトピー同値・群の同型の主張。
//!
//! | 書き方 | 部品 |
//! |---|---|
//! | $\pi_1(S^1\vee S^1)$・$H_2(T^2;\mathbb Q)$・$\tilde H_0(X)$・$\pi_1(X)\cong\mathbb Z^2$ | 図形の式の読みは [`space`]、計算は [`invariants`]、群は [`groups`] |
//! | $\chi(S^2)=2$・$\sum_k(-1)^k\operatorname{rank}H_k(X)$・$b_1(X)$ | 数に書き直して、今までの道に渡す（[`numbers`]） |
//! | $X\cong Y$・$X\simeq Y$・$X\text{ は単連結}$ | [`claims`] |
//! | $\partial_1=(\dots)$・$\partial_1\partial_2=0$・$\ker\partial_1/\operatorname{im}\partial_2$ | 境界の行列の名前にする（[`renamed`]）・[`complex`] |
//!
//! [`open`] は `generic::open` の頭で呼ばれ、受け持つ行を `@homotopy(番号)` に替える。図形と読めない行・自分の記号の無い行には触らない。
//! テストは `core/tests/homotopy_rows.rs`

use std::cell::RefCell;

use crate::eval::Params;
use crate::scene::Scene;
use crate::views::{Row, Shaped};

mod claims;
mod complex;
mod groups;
mod invariants;
mod limits;
mod maps;
mod numbers;
mod page;
mod space;

use page::Page;

const HEAD: &str = "@homotopy(";

/// 行の答え
#[derive(Debug, Clone, Default)]
struct Shown {
    kind: String,
    notes: Vec<String>,
    uses: Vec<String>,
    defines: Option<String>,
}

impl Shown {
    fn new(kind: impl Into<String>) -> Shown {
        Shown { kind: kind.into(), ..Shown::default() }
    }

    fn note(mut self, n: impl Into<String>) -> Shown {
        let n = n.into();
        if !n.is_empty() {
            self.notes.push(n);
        }
        self
    }

    /// 真偽か、決められない理由
    fn truth(v: Option<bool>, why: &str) -> Shown {
        match v {
            Some(v) => Shown::new(if v { "成り立つ（真）" } else { "成り立たない（偽）" }).note(why),
            None => Shown::new(format!("真偽は決められません（{why}）")),
        }
    }
}

thread_local! {
    static SHOWN: RefCell<Vec<(String, Shown)>> = const { RefCell::new(Vec::new()) };
    /// 数の文に書き直した行の、注と使った名前
    static TOLD: RefCell<(Vec<String>, Vec<String>)> = const { RefCell::new((Vec::new(), Vec::new())) };
}

/// 境界の行列 `@diff(1) =⟦…⟧` の名前（`∂_1` は、行列の名前として読めないので）
fn renamed(src: &str, rows: &mut [String]) -> Option<String> {
    let head = |l: &str| -> Option<String> {
        let (h, r) = l.split_once('=')?;
        let k = h.trim().strip_prefix("@diff(")?.strip_suffix(')')?;
        (!k.is_empty() && k.chars().all(|c| c.is_ascii_digit()) && r.trim().starts_with('⟦')).then(|| k.to_string())
    };
    if !src.lines().chain(rows.iter().map(String::as_str)).any(|l| head(l).is_some()) {
        return None;
    }
    // ∂_1 などの、番号のもの全部
    let go = |l: &str| {
        let mut out = l.to_string();
        let mut from = 0;
        while let Some(k) = out[from..].find("@diff(").map(|k| k + from) {
            let inner = &out[k + 6..];
            let end = inner.find(')').unwrap_or(inner.len());
            if end > 0 && inner[..end].chars().all(|c| c.is_ascii_digit()) {
                let new = format!("{{partial}}_{}", &inner[..end]);
                out.replace_range(k..k + 6 + end + 1, &new);
                from = k + new.len();
            } else {
                from = k + 6;
            }
        }
        out
    };
    rows.iter_mut().for_each(|r| *r = go(r));
    Some(src.lines().map(go).collect::<Vec<_>>().join("\n"))
}

/// $H(x,0)=f(x)$ の形がありそうか
fn at_the_end(line: &str) -> bool {
    line.starts_with(|c: char| c.is_uppercase()) && [",0)", ",1)"].iter().any(|w| line.contains(w)) && line.contains('=')
}

/// 代数的位相の行がありそうか（字の並びだけ。全部の行で呼ばれる）
fn maybe(line: &str) -> bool {
    line.contains(['≅', '≇', '≃', '≄', '∨', '⋕', '⊔', '⨿'])
        || line.contains(['∈', '∉']) && line.contains('…')
        || at_the_end(line)
        || ["{chi}", "{pi}_", "H_", "H^(", "_H}_", "b_", "{beta}_", "Im ", "im ", "{Im}", "連結", "可縮", "コンパクト", "向き付け", "多様体", "connected", "contractible", "{Sigma}", "∪_", "D^(", "T^(", "T^( ", "CS^", "C(S^", "S^(", "×_(", "@sequence(", "@adic(", "_(n+1)", "∈ℤ/"].iter().any(|w| line.contains(w))
}

/// 式の一覧 `src`（改行区切り）と、これから読む行 `rows` の、代数的位相の行を開く。返すのは書き直した `src`（変わらなければ None）
pub(crate) fn open(src: &str, rows: &mut [String], params: &Params) -> Result<Option<String>, String> {
    let named = renamed(src, rows);
    let src = named.as_deref().unwrap_or(src);
    if rows.iter().any(|r| maybe(r)) {
        let page = Page::new(src, rows, params);
        for r in rows.iter_mut() {
            let t = r.trim().to_string();
            if !maybe(&t) || t.starts_with(HEAD) {
                continue;
            }
            page.forget();
            if let Some(mut s) = claims::read(&t, &page)? {
                s.uses = page.uses();
                let n = t.bytes().chain(s.kind.bytes()).chain(s.notes.iter().flat_map(|n| n.bytes())).fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3));
                let key = format!("{HEAD}{})", n % 1_000_000_007);
                SHOWN.with(|x| {
                    let mut x = x.borrow_mut();
                    x.retain(|l| l.0 != key);
                    x.push((key.clone(), s));
                });
                *r = key;
                continue;
            }
            page.forget();
            let text = match limits::rewritten(&t, &page).or_else(|| maps::read(&t, &page)) {
                Some(x) => Some(x),
                None => numbers::read(&t, &page)?,
            };
            if let Some((new, notes)) = text {
                TOLD.with(|x| *x.borrow_mut() = (notes, page.uses()));
                *r = new;
            }
        }
    }
    Ok(named)
}

/// 前の行の答えを忘れる（`generic::install` の頭）
pub(crate) fn forget() {
    SHOWN.with(|s| s.borrow_mut().clear());
    TOLD.with(|t| *t.borrow_mut() = (Vec::new(), Vec::new()));
}

/// 行を読んだ後に、数に書き直した行の注と、使った名前を付ける
pub(crate) fn explain(params: &Params) {
    TOLD.with(|t| {
        let t = t.borrow();
        crate::space::note(&t.1, params);
        t.0.iter().for_each(|n| crate::expand::add_note(n));
    });
}

/// 行 `@homotopy(番号)`
pub(crate) fn row(row: &Row) -> Result<Shaped, String> {
    let t = row.source.trim();
    if !t.starts_with(HEAD) {
        return Ok(Shaped::No);
    }
    let Some(s) = SHOWN.with(|x| x.borrow().iter().find(|l| l.0 == t).map(|l| l.1.clone())) else { return Ok(Shaped::No) };
    crate::space::note(&s.uses, row.params);
    if let Some(n) = &s.defines {
        crate::expand::mark_def_line(n, Some(s.kind.clone()));
    }
    let mut out = Scene::new(s.kind);
    s.notes.iter().for_each(|n| out.note(n.clone()));
    Ok(Shaped::Scene(out))
}
