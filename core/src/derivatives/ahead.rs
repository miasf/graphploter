//! 微分の書き方のうち、一覧のほかの段より**先に**読む行（[`crate::generic::open`] の入口が呼ぶ）。
//!
//! ほかの段は、決めていない文字を数・関数の引数と読むので、$F(u+tv)$ の極限・$\varepsilon$・行列の成分の文字は、その前にここで値にする。
//! どの段も、自分の形でなければ何もしない。読んだ決まりの注と、文から消えた名前は、[`crate::textbook::open`] が [`told`] で受け取る

use std::cell::RefCell;

use crate::eval::Params;
use crate::textbook::{Read, Sheet};

type Step = fn(&str, &Sheet, &mut Vec<String>) -> Read;
/// 決めていない群・環・整数の文字・番号の主張の段。条件で決める定義 `d=g(a,b):⇔d∣a∧…` には掛けない
const CLAIMS: &[Step] = &[crate::textbook::any_group::read, crate::textbook::any_ring::read, crate::textbook::element_orders::read, crate::textbook::predicate_steps::read, crate::textbook::letter_orders::read, crate::textbook::group_theorems::read, crate::textbook::graph_counts::read, crate::textbook::whole_claims::read, crate::textbook::indexed_claims::read];
const STEPS: &[Step] = &[crate::textbook::chance::read, crate::textbook::samples::read, crate::textbook::given_equations::read, crate::textbook::angle_equations::read, crate::textbook::set_sizes::read, crate::textbook::above::read, crate::extrema::claims::read, super::nilpotent::read, super::functional::early, super::function_slots::wronskian, super::function_slots::laplace, super::index_families::read, super::leibniz_chain::read, super::solutions::partial, super::solutions::read, super::any_function::read, super::any_field::read, super::matrix::early, super::kept::read];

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

/// 自作の関数を決める行 `f(n)=…`・`g(a,b)=…` か（$\varphi(p)=p-1$ のような、決まった名前の行は違う）
fn function_head(row: &str) -> bool {
    let Some((head, body)) = row.split_once('=') else { return false };
    let head: String = head.chars().filter(|c| !c.is_whitespace()).collect();
    let Some((name, args)) = head.strip_suffix(')').and_then(|h| h.split_once('(')) else { return false };
    let args: Vec<&str> = args.split(',').collect();
    let letter = |n: &str| n.len() == 1 && n.starts_with(|c: char| c.is_ascii_lowercase());
    name.len() == 1 && name.starts_with(|c: char| c.is_ascii_alphabetic()) && args.iter().enumerate().all(|(k, a)| letter(a) && !args[..k].contains(a)) && !body.contains(['⇔', '⇒'])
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
    // 行で決めていない F_n・S(n,k)・p(n)（教科書で意味の決まった数）
    if let Some(read) = if crate::implicit_maps::fragment() { None } else { crate::textbook::number_names::open(src, rows, params, &mut |row, note| TOLD.with(|t| t.borrow_mut().push((row.trim().into(), vec![note], Vec::new())))) } {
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
    let lines: Vec<String> = src.lines().map(|l| l.trim().to_string()).filter(|l| !crate::consistent::whole(l)).collect();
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
        let defines = function_head(&row) || crate::implicit_maps::fragment() || row.contains(":⇔") || row.contains(":=") || row.contains('≔');
        for step in CLAIMS.iter().filter(|_| !defines).chain(STEPS) {
            let mut notes = Vec::new();
            super::USED.with(|u| u.borrow_mut().clear());
            let Some(new) = step(&row, &sheet, &mut notes)? else { continue };
            let names = super::reached(super::USED.take(), &sheet);
            TOLD.with(|t| t.borrow_mut().push((new.trim().into(), notes, names)));
            rows[k] = new;
            break;
        }
    }
    Ok(None)
}
