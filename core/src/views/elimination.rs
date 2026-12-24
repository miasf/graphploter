//! 掃き出し・基本行列・連立方程式・LU（文書 37 の LN3）。
//!
//! | 行 | いつ | 図 |
//! |---|---|---|
//! | $[A\mid b]$・$[A\mid I]$ | いつも | 右に並べた行列の掃き出し |
//! | 行列（`A=⟦…⟧`・`A`・`rref(A)`・`echelon(A)`） | ⚙ `linalg=elim` | 行の矢印と、張る平行四辺形・平行六面体 |
//! | $A\mathbf x=\mathbf b$・1 次式の連立 $x+2y=3,\ 2x-y=1$ | ⚙ `linalg=elim` | 行ごとの直線・平面。交わりは動かない |
//! | $PA=LU$・$A=LU$・$A=LDL^{\mathsf T}$・$A=CR$ | 右辺の名前がまだ無いとき | 分解（[`claims`]）。名前は式で使える。全部決まっていれば、成り立つかを答える |
//!
//! 図と ▶ は [`figure`]、1 手ずつの行列・基本行列・倍率・文字の場合の表は [`answer`]（画面の `EliminationPanel.svelte` が表にする）。
//! 値になる名前は [`values`]。計算の芯は `fieldnum::elimination`（成分の種類を知らない）

mod cases;
mod claims;
mod figure;
mod plan;
pub(crate) mod values;

pub(crate) use claims::claim;

use fieldnum::elimination::Goal;

use super::{Answer, Row, Shaped};
use crate::parser::{Expr, Rel};
use crate::scene::{text, Scene};
use plan::{Plan, Problem, Right};
use values::Split;

/// ⚙ の「見せ方」の鍵と値（`web/src/lib/subspacesView.ts`）
const SHOW: &str = "linalg";
const ELIM: &str = "elim";

/// 行が掃き出す行列（この機能の行でなければ None）
fn problem(row: &Row) -> Result<Option<(Problem, Option<String>)>, String> {
    let line = row.source;
    if let Some(found) = decomposed(row)? {
        return Ok(Some((found, None)));
    }
    let names = crate::expand::names();
    if line.starts_with('[') && line.contains('∣') {
        return Ok(match crate::parser::parse_with(line, &names) {
            Ok(Expr::Op { op, args }) if op == "beside" => {
                // 成分を読めないときは、その理由を出す
                crate::expand::expand(&Expr::Op { op, args: args.clone() }, row.params)?;
                Problem::joined(row, &args)?.map(|p| (p, None))
            }
            _ => None,
        });
    }
    if row.settings.text(SHOW) != Some(ELIM) {
        return Ok(None);
    }
    let Ok(chains) = crate::parser::parse_system_with(line, &names) else { return Ok(None) };
    let [chain] = chains.as_slice() else { return Ok(Problem::system(row, &chains)?.map(|p| (p, None))) };
    let (expr, name) = match (chain.rels.as_slice(), chain.exprs.as_slice()) {
        ([], [e]) => (e, None),
        ([Rel::Eq], [Expr::Var(n), _]) if matches!(crate::expand::definition_line(&chain.exprs[0]), Some((_, 0, _))) => (&chain.exprs[0], Some(n.clone())),
        ([Rel::Eq], [left, right]) => return Ok(Problem::equation(row, left, right)?.map(|p| (p, None))),
        _ => return Ok(None),
    };
    // rref(A) の行は、A の掃き出し
    let (inner, goal) = match expr {
        Expr::Op { op, args } if op == "rref" && args.len() == 1 => (&args[0], Some(Goal::Reduced)),
        Expr::Op { op, args } if op == "echelon" && args.len() == 1 => (&args[0], Some(Goal::Echelon)),
        e => (e, None),
    };
    let found = match inner {
        Expr::Op { op, args } if op == "beside" => Problem::joined(row, args)?,
        e => Problem::matrix(row, e)?,
    };
    Ok(found.filter(|p| p.cols > 1).map(|p| (Problem { goal, ..p }, name)))
}

/// 分解の行・分解の命令 `plu(A)` が掃き出す行列
fn decomposed(row: &Row) -> Result<Option<Problem>, String> {
    let (how, source, names) = match super::head(row.source) {
        Some(h) if Split::of_command(&h.name).is_some() && !row.params.contains_key(&h.name) && crate::expand::current_defs().get(&h.name).is_none() => {
            let (Some(how), Some([a])) = (Split::of_command(&h.name), h.args.as_deref()) else { return Ok(None) };
            (how, a.text.clone(), how.names().iter().map(|n| n.to_string()).collect())
        }
        _ => {
            let Some(line) = claims::read(row.source) else { return Ok(None) };
            let own = crate::expand::current_defs().views.iter().any(|c| c.line == row.source && !c.names.is_empty() && c.feature == "elimination");
            if !own {
                return Ok(None);
            }
            (line.how, line.source, line.names.iter().map(|n| shown(n)).collect())
        }
    };
    let e = crate::parser::parse_with(&source, &crate::expand::names()).map_err(|e| e.to_string())?;
    let p = Problem::matrix(&Row { settings: &super::Settings::default(), ..*row }, &e)?;
    let p = p.ok_or_else(|| format!("{source} は、成分が数とスライダーの行列にしてください"))?;
    Ok(Some(Problem { split: Some(how), names, ..p }))
}

/// 見せる名前（`L_1` → L₁）
fn shown(name: &str) -> String {
    let (head, digits) = name.split_once('_').unwrap_or((name, ""));
    let low = digits.chars().filter_map(|c| "₀₁₂₃₄₅₆₇₈₉".chars().nth(c.to_digit(10)? as usize)).collect::<String>();
    format!("{}{low}", head.trim_matches(['{', '}']))
}

/// 全部の名前が決まっている $A=LU$・$PA=LU$: 成り立つか
fn equality(row: &Row) -> Result<Option<Scene>, String> {
    let defs = crate::expand::current_defs();
    if !defs.views.iter().any(|c| c.line == row.source && c.names.is_empty() && c.feature == "elimination") {
        return Ok(None);
    }
    let Some((left, right)) = row.source.split_once('=') else { return Ok(None) };
    // 行列の主張と同じ道（左辺が名前だけだと定義と読まれるので、左右を入れ替える）
    crate::views::matrix_rows::row(&format!("{} = {}", right.trim(), left.trim()), row.params).transpose()?;
    Ok(crate::expand::kind_label().map(Scene::new))
}

pub fn row(row: &Row) -> Result<Shaped, String> {
    if let Some(s) = equality(row)? {
        return Ok(Shaped::Scene(s));
    }
    let Some((p, name)) = problem(row)? else { return Ok(Shaped::No) };
    let plan = Plan::new(row, &p)?;
    let count = plan.moves.len();
    let what = match (p.split, p.goal.or_else(|| (row.settings.text(plan::GOAL) == Some("echelon")).then_some(Goal::Echelon))) {
        (Some(how), _) => format!("分解 {}", match how {
            Split::Lu => "A = LU（行を入れ替えない）",
            Split::Plu => "PA = LU",
            Split::Ldl => "A = LDLᵀ",
            Split::Cr => "A = CR（C はピボットの列、R は簡約した階段形の行）",
        }),
        (None, Some(Goal::Echelon)) => format!("{} の掃き出し（階段形まで）", p.label),
        _ => format!("{} の掃き出し", p.label),
    };
    let mut out = Scene::new(if count == 0 { format!("{what}（もう終わっている形）") } else { format!("{what}（{count} 手）") });
    plan.notes.iter().for_each(|n| out.note(n.clone()));
    if row.draw {
        figure::draw(row, &p, &plan, &mut out);
    }
    if let Some(n) = name {
        crate::expand::mark_def_line(&n, Some(out.kind.clone()));
    }
    Ok(Shaped::Scene(out))
}

/// `plu(A)`・`ldl(A)` の行
pub fn command(r: &Row) -> Result<Shaped, String> {
    row(r)
}

fn list(items: impl IntoIterator<Item = String>) -> String {
    format!("[{}]", items.into_iter().collect::<Vec<_>>().join(","))
}

fn texts(v: &[String]) -> String {
    list(v.iter().map(|s| text(s)))
}

/// 手順の表と、文字の場合の表（JSON。読む側は `web/src/lib/views/elimination.ts`）
pub fn answer(row: &Row, _: &str) -> Result<Answer, String> {
    let Some((p, _)) = problem(row)? else { return Err("この行には、掃き出す行列がありません".into()) };
    let plan = Plan::new(row, &p)?;
    let clear = |b: &plan::Board| list((0..p.rows).map(|to| list((0..p.rows).map(|from| text(&if to == from { String::new() } else { plan::clearing(&p, b, to, from) })))));
    let moves = plan.moves.iter().map(|m| {
        let changed = match m.kind {
            plan::Kind::Swap(i, j) => vec![i, j],
            plan::Kind::Scale(i, _) => vec![i],
            plan::Kind::Add { to, .. } => vec![to],
        };
        format!(
            "{{\"code\":{},\"say\":{},\"factor\":{},\"total\":{},\"elementary\":{},\"product\":{},\"grid\":{},\"clear\":{},\"changed\":{:?}}}",
            text(&m.code), text(&m.say), text(&m.factor), text(&m.total), texts(&m.elementary), texts(&m.product), texts(&m.after.text), clear(&m.after), changed
        )
    });
    let (cases, problem) = match cases::table(&p, row.params) {
        None => ("null".to_string(), "null".to_string()),
        Some(Err(why)) => ("null".into(), text(&why)),
        Some(Ok(list_)) => (
            list(list_.iter().map(|c| {
                format!(
                    "{{\"conditions\":{},\"path\":{},\"rank\":{},\"verdict\":{},\"result\":{},\"now\":{}}}",
                    texts(&c.conditions), list(c.path.iter().map(|(t, yes)| format!("[{},{yes}]", text(t)))), c.rank, text(&c.verdict), texts(&c.result), c.now
                )
            })),
            "null".into(),
        ),
    };
    let head = format!(
        "{{\"label\":{},\"rows\":{},\"cols\":{},\"lead\":{},\"square\":{},\"system\":{},\"split\":{},\"exact\":{},\"own\":{},\"det\":{},\"pivots\":{:?},\"start\":{},\"clear\":{},\"moves\":{},\"cases\":{cases},\"casesProblem\":{problem}}}",
        text(&p.label), p.rows, p.cols, p.lead, p.rows == p.lead, p.right == Right::Vector, p.split.is_some(), p.numbers.exact(), plan.own,
        plan.det.as_deref().map_or("null".into(), text), plan.pivots, texts(&plan.start.text), clear(&plan.start), list(moves)
    );
    Ok(Answer { head, data: Vec::new() })
}
