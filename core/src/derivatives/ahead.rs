//! 微分の書き方のうち、一覧のほかの段より**先に**読む行（[`crate::generic::open`] の入口が呼ぶ）。
//!
//! ほかの段は、決めていない文字を数・関数の引数と読むので、$F(u+tv)$ の極限・$\varepsilon$・行列の成分の文字は、その前にここで値にする。
//! どの段も、自分の形でなければ何もしない。読んだ決まりの注と、文から消えた名前は、[`crate::textbook::open`] が [`told`] で受け取る

use std::cell::RefCell;

use crate::eval::Params;
use crate::textbook::{Read, Sheet};

type Step = fn(&str, &Sheet, &mut Vec<String>) -> Read;
const STEPS: &[Step] = &[super::transforms::read, super::distributions::read, crate::textbook::split_integrals::defined_norm, crate::textbook::special_rules::read, crate::textbook::function_norms::read, crate::textbook::inner_products::read, crate::textbook::any_sets::read, crate::textbook::any_integrals::read, crate::textbook::split_integrals::lengths, crate::textbook::split_integrals::unequal, crate::textbook::split_integrals::ranged, crate::textbook::function_norms::weighted, crate::textbook::split_integrals::members, crate::textbook::split_integrals::sequence_norm, crate::textbook::split_integrals::read, crate::textbook::chance::read, crate::textbook::samples::read, crate::textbook::given_equations::read, crate::textbook::angle_equations::read, crate::textbook::set_sizes::read, crate::textbook::above::read, crate::extrema::claims::read, super::nilpotent::read, super::functional::early, super::function_slots::wronskian, super::function_slots::laplace, super::index_families::read, super::leibniz_chain::read, super::solutions::partial, super::solutions::read, super::any_function::read, super::any_field::read, super::matrix::early, super::kept::read];

/// [`STEPS`] の中の、微分の段の初め（数を入れて調べる `above` などの遅い段とは比べない）。この後の段が「真」と答えられる行は、そちらの答え（範囲の条件や定義の名前が付く）を使う
const LATER: usize = 21;
/// 比べる段: 超関数と特殊関数（ほかの新しい段の行は、後の段が読まない）
const DISTRIBUTIONS: usize = 1;
const SPECIAL: usize = 3;

/// 後の段 `rest` の答えを使うか: 新しい答え `new` と食い違わない「真」・「偽」
fn kept(new: &str, rest: &[Step], row: &str, sheet: &Sheet) -> bool {
    let Some(mine) = super::answered(new) else { return false };
    super::USED.with(|u| {
        let used = u.take();
        let old = rest.iter().find_map(|s| s(row, sheet, &mut Vec::new()).ok().flatten()).and_then(|t| super::answered(&t));
        u.replace(used);
        old.is_some_and(|o| o.kind.contains("（真）") || o.kind.contains("（偽）") && !mine.kind.contains("（真）"))
    })
}

/// [`STEPS`] の前に、どれも順に掛ける段（書き方をそろえる）
const FIRST: &[Step] = &[super::strict::read];

/// 読んだ行の文・注・使った名前
type Told = (String, Vec<String>, Vec<String>);

thread_local! {
    static TOLD: RefCell<Vec<Told>> = const { RefCell::new(Vec::new()) };
}

/// 読む行のうち、先に読んだものの注と名前
pub(crate) fn told(rows: &[String]) -> Vec<Told> {
    TOLD.with(|t| t.borrow().iter().filter(|x| rows.iter().any(|r| r.trim() == x.0)).cloned().collect())
}

/// 書き直した行 `row` が使った名前を覚える（[`super::names`]）
pub(super) fn tell(row: &str, names: Vec<String>) {
    TOLD.with(|t| t.borrow_mut().push((row.trim().into(), Vec::new(), names)));
}

/// 読む行を書き換える。一覧の行 `src` が変わったときだけ、その文を返す
pub(crate) fn open(src: &str, rows: &mut [String], params: &Params) -> Read {
    TOLD.with(|t| t.borrow_mut().retain(|x| rows.iter().any(|r| r.trim() == x.0)));
    if let Some(read) = super::functional::plain_heads(src, rows) {
        return Ok(Some(read));
    }
    let mut told = |row: &str, note: String, names: Vec<String>| TOLD.with(|t| t.borrow_mut().push((row.trim().into(), vec![note], names)));
    if let Some(read) = super::matrix_images::open(src, rows, params, &mut told)? {
        return Ok(Some(read));
    }
    let mut used = |row: &str, names: Vec<String>| TOLD.with(|t| t.borrow_mut().push((row.trim().into(), Vec::new(), names)));
    if let Some(read) = super::formal::open(src, rows, params, &mut used) {
        return Ok(Some(read));
    }
    if let Some(read) = super::alike::definitions(src, rows, params) {
        return Ok(Some(read));
    }
    if let Some(read) = super::alike::open(src, rows, params, &mut used) {
        return Ok(Some(read));
    }
    let lines: Vec<String> = src.lines().map(|l| l.trim().to_string()).collect();
    for k in 0..rows.len() {
        let mut row = rows[k].trim().to_string();
        if row.is_empty() || super::answered(&row).is_some() {
            continue;
        }
        // 番号で書いた偏微分は、引数の名前で
        if let Some(whole) = super::numbered::read(&row, &Sheet::new(params, &lines, std::slice::from_ref(&rows[k])), &mut Vec::new())? {
            rows[k] = whole.clone();
            row = whole;
        }
        // 略した引数を補ってから、ほかの段へ
        if let Some(whole) = super::bare::read(&row, &Sheet::new(params, &lines, std::slice::from_ref(&rows[k])), &mut Vec::new())? {
            rows[k] = whole.clone();
            row = whole;
        }
        for step in FIRST {
            let sheet = Sheet::new(params, &lines, std::slice::from_ref(&rows[k]));
            let mut notes = Vec::new();
            super::USED.with(|u| u.borrow_mut().clear());
            let Some(new) = step(&row, &sheet, &mut notes)? else { continue };
            let names = super::reached(super::USED.take(), &sheet);
            TOLD.with(|t| t.borrow_mut().push((new.trim().into(), notes, names)));
            rows[k] = new.trim().into();
            row = rows[k].clone();
        }
        if super::answered(&row).is_some() {
            continue;
        }
        let sheet = Sheet::new(params, &lines, std::slice::from_ref(&rows[k]));
        for (at, step) in STEPS.iter().enumerate() {
            let mut notes = Vec::new();
            super::USED.with(|u| u.borrow_mut().clear());
            let Some(new) = step(&row, &sheet, &mut notes)? else { continue };
            if [DISTRIBUTIONS, SPECIAL].contains(&at) && kept(&new, &STEPS[LATER..], &row, &sheet) {
                continue;
            }
            let names = super::reached(super::USED.take(), &sheet);
            TOLD.with(|t| t.borrow_mut().push((new.trim().into(), notes, names)));
            rows[k] = new;
            break;
        }
    }
    Ok(None)
}
