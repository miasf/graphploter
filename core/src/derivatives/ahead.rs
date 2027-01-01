//! 微分の書き方のうち、一覧のほかの段より**先に**読む行（[`crate::generic::open`] の入口が呼ぶ）。
//!
//! ほかの段は、決めていない文字を数・関数の引数と読むので、$F(u+tv)$ の極限・$\varepsilon$・行列の成分の文字は、その前にここで値にする。
//! どの段も、自分の形でなければ何もしない。読んだ決まりの注と、文から消えた名前は、[`crate::textbook::open`] が [`told`] で受け取る

use std::cell::RefCell;

use crate::eval::Params;
use crate::textbook::{Read, Sheet};

type Step = fn(&str, &Sheet, &mut Vec<String>) -> Read;
const STEPS: &[Step] = &[super::transforms::read, super::distributions::read, crate::textbook::split_integrals::defined_norm, crate::textbook::special_rules::read, crate::textbook::function_norms::read, crate::textbook::inner_products::read, crate::textbook::any_sets::read, crate::textbook::any_integrals::read, crate::textbook::split_integrals::lengths, crate::textbook::split_integrals::unequal, crate::textbook::split_integrals::ranged, crate::textbook::function_norms::weighted, crate::textbook::split_integrals::members, crate::textbook::split_integrals::sequence_norm, crate::textbook::split_integrals::read, crate::textbook::any_group::read, crate::textbook::any_ring::read, crate::textbook::predicate_steps::read, crate::textbook::letter_orders::read, crate::textbook::group_theorems::read, crate::textbook::graph_counts::read, crate::textbook::whole_claims::read, crate::textbook::indexed_claims::read, crate::textbook::chance::read, crate::textbook::samples::read, crate::textbook::dimension_rows::read, crate::textbook::orthogonal_forms::read, crate::textbook::vector_heads::read, crate::textbook::matrix_rules::read, crate::textbook::vector_rules::read, super::any_order::read, crate::limits_state::convergence_words::read, super::formal_series::read, crate::textbook::sequence_laws::read, crate::textbook::function_laws::read, crate::complex_given::functions::read, crate::complex_given::operators::read_row, crate::textbook::given_equations::read, crate::textbook::angle_equations::read, crate::textbook::set_sizes::read, crate::views::any_letters::worded, crate::textbook::characteristic::read, crate::textbook::first_order::read, crate::textbook::family_laws::read, crate::textbook::omitted_all::read, crate::textbook::listed_equalities::read, crate::textbook::closures::read, crate::textbook::above::read, crate::extrema::claims::read, super::nilpotent::read, super::functional::early, super::function_slots::wronskian, super::function_slots::laplace, super::index_families::read, super::leibniz_chain::read, slashed, super::solutions::partial, super::solutions::read, crate::textbook::boundary_theorems::read, crate::textbook::round_regions::read, crate::textbook::motions::read, super::any_function::read, super::any_field::read, crate::textbook::motions::identities, super::matrix::early, super::unknown::read, super::kept::read, crate::textbook::mean_values::read];

/// $e^{-x^2/4kt}$・$V_0e^{-t/RC}$ の $/4kt$ を、決まりどおり $\frac{x^2}4\cdot kt$ と読むと解でなく、分母の全部 $\frac{x^2}{4kt}$ と読めば解になるときは、後の読みで答える
fn slashed(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if !line.contains(['\'', '_']) && !line.contains("@diff(") || !sheet.lines.iter().any(|l| l.contains('/')) {
        return Ok(None);
    }
    let whole = |l: &String| -> String {
        let Some(s) = crate::generic::Scan::new(l) else { return l.clone() };
        let (mut out, mut from) = (String::new(), 0);
        for k in 0..s.len_tokens() {
            if s.tok(k) != Some(&crate::parser::Tok::Slash) || s.start(k) < from {
                continue;
            }
            let last = (k + 1..s.len_tokens()).take_while(|j| matches!(s.tok(*j), Some(crate::parser::Tok::Num(_) | crate::parser::Tok::Var(_)))).last();
            let Some(last) = last.filter(|j| *j > k + 1) else { continue };
            out += &format!("{}({})", s.chars(from, s.end(k)), s.chars(s.start(k + 1), s.end(last)));
            from = s.end(last);
        }
        out + &s.chars(from, s.len())
    };
    let own = line.trim();
    let others: Vec<String> = sheet.lines.iter().filter(|l| l.trim() != own).map(whole).collect();
    if others.iter().zip(sheet.lines.iter().filter(|l| l.trim() != own)).all(|(a, b)| a == b) {
        return Ok(None);
    }
    let read = |sheet: &Sheet| -> Result<Option<(String, String, Vec<String>)>, String> {
        for step in [super::solutions::partial as Step, super::solutions::read, crate::textbook::motions::read] {
            let mut notes = Vec::new();
            if let Some(t) = step(line, sheet, &mut notes)? {
                return Ok(super::answered(&t).map(|a| (t, a.kind, notes)));
            }
        }
        Ok(None)
    };
    if !read(sheet)?.is_some_and(|a| a.1.contains("成り立たない（偽）")) {
        return Ok(None);
    }
    let rows = [line.to_string()];
    let Some((t, _, more)) = read(&Sheet::new(sheet.params, &others, &rows))?.filter(|a| a.1.starts_with("成り立つ（真）")) else { return Ok(None) };
    notes.extend(more);
    notes.push("上の行の / の後ろに並べた文字は、全部が分母と読みました（x²/4kt は x²/(4kt)）。分数で書けば、読み方が 1 つに決まります".into());
    Ok(Some(t))
}

/// [`STEPS`] の前に、どれも順に掛ける段（書き方をそろえる）
const FIRST: &[Step] = &[super::strict::read, super::parametric::read, crate::textbook::bare_bounds::read, crate::complex_given::bare_partials::read, crate::complex_given::cross_ratio::read];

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

/// 先に読んだ行の注を覚える
pub(super) fn noted(row: &str, notes: Vec<String>) {
    note(row, notes);
}

/// この段より前に答えた行の注を覚える
pub(crate) fn note(row: &str, notes: Vec<String>) {
    TOLD.with(|t| t.borrow_mut().push((row.trim().into(), notes, Vec::new())));
}

/// 読む行を書き換える。一覧の行 `src` が変わったときだけ、その文を返す
pub(crate) fn open(src: &str, rows: &mut [String], params: &Params) -> Read {
    TOLD.with(|t| t.borrow_mut().retain(|x| rows.iter().any(|r| r.trim() == x.0)));
    // N'=rN(1-N/K) の N(…) は積。ほかの段が、裸の N に引数を補う前に
    for row in rows.iter_mut().filter(|r| r.contains('=') && (r.contains('\'') || r.contains("@diff("))) {
        for (name, args) in src.lines().filter_map(|l| crate::parser::definition_head(l.trim())) {
            if args.len() == 1 && row.contains(name.as_str()) {
                let now = crate::textbook::motions::products(row, &name);
                if now != *row {
                    *row = now;
                }
            }
        }
    }
    if let Some(read) = super::functional::plain_heads(src, rows) {
        return Ok(Some(read));
    }
    // 極限の変数 h と、別の行の関数 h(x) を分ける
    if let Some(read) = super::own_letters::open(src, rows, params) {
        return Ok(Some(read));
    }
    let mut told = |row: &str, note: String, names: Vec<String>| TOLD.with(|t| t.borrow_mut().push((row.trim().into(), vec![note], names)));
    if let Some(read) = super::matrix_images::open(src, rows, params, &mut told)? {
        return Ok(Some(read));
    }
    // 行で決めていない F_n・S(n,k)・p(n)（教科書で意味の決まった数）
    if let Some(read) = crate::textbook::number_names::open(src, rows, params, &mut |row, note| TOLD.with(|t| t.borrow_mut().push((row.trim().into(), vec![note], Vec::new())))) {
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
        for step in STEPS {
            let mut notes = Vec::new();
            super::USED.with(|u| u.borrow_mut().clear());
            let Some(new) = crate::textbook::letter_rows::aside(|| step(&row, &sheet, &mut notes))? else { continue };
            let names = super::reached(super::USED.take(), &sheet);
            TOLD.with(|t| t.borrow_mut().push((new.trim().into(), notes, names)));
            rows[k] = new;
            break;
        }
    }
    Ok(None)
}
