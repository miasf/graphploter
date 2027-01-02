//! 微分の書き方のうち、一覧のほかの段より**先に**読む行（[`crate::generic::open`] の入口が呼ぶ）。
//!
//! ほかの段は、決めていない文字を数・関数の引数と読むので、$F(u+tv)$ の極限・$\varepsilon$・行列の成分の文字は、その前にここで値にする。
//! どの段も、自分の形でなければ何もしない。読んだ決まりの注と、文から消えた名前は、[`crate::textbook::open`] が [`told`] で受け取る

use std::cell::RefCell;

use crate::eval::Params;
use crate::textbook::{Read, Sheet};

type Step = fn(&str, &Sheet, &mut Vec<String>) -> Read;
/// 決めていない文字の主張（[`CLAIMS`]）より前に掛ける段
const BEFORE: &[Step] = &[super::transforms::read, super::distributions::read, crate::textbook::split_integrals::defined_norm, crate::textbook::special_rules::read, crate::textbook::function_norms::read, crate::textbook::inner_products::read, crate::textbook::any_sets::read, crate::textbook::any_integrals::read, crate::textbook::split_integrals::lengths, crate::textbook::split_integrals::unequal, crate::textbook::split_integrals::ranged, crate::textbook::function_norms::weighted, crate::textbook::split_integrals::members, crate::textbook::split_integrals::sequence_norm, crate::textbook::split_integrals::read];
/// 決めていない群・環・整数の文字・番号の主張の段。条件で決める定義 `d=g(a,b):⇔d∣a∧…` には掛けない
const CLAIMS: &[Step] = &[crate::textbook::declared_elements::read, crate::textbook::block_letters::read, crate::textbook::division_rows::read, crate::first_sight::read, crate::textbook::any_group::read, crate::textbook::any_ring::read, crate::textbook::element_orders::read, crate::textbook::predicate_steps::read, crate::textbook::letter_orders::read, crate::textbook::group_theorems::read, crate::textbook::log_upper::read, crate::textbook::graph_counts::read, crate::textbook::whole_claims::read, crate::textbook::indexed_claims::read];
const STEPS: &[Step] = &[crate::textbook::spaces::sizes, crate::textbook::spaces::known, crate::textbook::spaces::read, crate::textbook::accumulation::read, crate::textbook::well_defined::read, crate::textbook::information::read, crate::textbook::growth_laws::read, crate::textbook::bit_lengths::read, crate::textbook::log_conditions::read, crate::textbook::written_graphs::read, crate::textbook::boolean_laws::read, crate::textbook::logic_equations::read, crate::textbook::matrix_norms::read, crate::textbook::extremum_laws::read, crate::textbook::extremum_pairs::read, crate::textbook::chance::read, crate::textbook::samples::read, crate::textbook::chance::data, crate::textbook::dimension_rows::read, crate::textbook::orthogonal_forms::read, crate::textbook::parallel_vectors::read, crate::textbook::vector_heads::read, crate::textbook::roles::read, crate::textbook::matrix_rules::read, crate::textbook::vector_rules::read, super::any_order::read, crate::limits_state::convergence_words::read, super::formal_series::read, crate::textbook::sequence_laws::read, crate::textbook::function_laws::read, crate::textbook::function_equations::read, crate::complex_given::functions::read, crate::complex_given::operators::read_row, crate::textbook::function_conditions::read, crate::textbook::coefficients::read, crate::textbook::given_equations::read, crate::textbook::angle_letters::read, crate::textbook::angle_equations::read, crate::textbook::exponent_equations::read, crate::textbook::sequence_letters::read, crate::textbook::vector_points::read, crate::textbook::induction_axiom::read, crate::textbook::multinomials::read, crate::textbook::set_sizes::read, crate::views::any_letters::worded, crate::textbook::characteristic::read, crate::textbook::first_order::read, crate::textbook::family_laws::read, crate::textbook::omitted_all::read, crate::textbook::listed_equalities::read, crate::textbook::closures::read, crate::textbook::quantified_above::read, crate::textbook::above::read, crate::textbook::letter_conditions::read];
/// 微分の段の初めから後（数を入れて調べる `above` などの遅い段は入れない）
const LATER: &[Step] = &[crate::extrema::claims::read, super::nilpotent::read, super::functional::early, super::function_slots::wronskian, super::function_slots::laplace, super::index_families::read, super::leibniz_chain::read, slashed, super::solutions::partial, super::solutions::read, crate::textbook::boundary_theorems::read, crate::textbook::round_regions::read, crate::textbook::motions::read, super::any_function::read, super::any_field::read, crate::textbook::motions::identities, super::matrix::early, super::unknown::read, super::kept::read, crate::textbook::mean_values::read, crate::textbook::recurrence_claims::read, crate::textbook::difference_errors::read, crate::textbook::symmetric_terms::read, crate::textbook::sum_inequalities::read, crate::textbook::open_letters::read, crate::textbook::ranged_letters::read, crate::textbook::given_equations::opened];

/// $e^{-x^2/4kt}$・$V_0e^{-t/RC}$ の $/4kt$ を、決まりどおり $\frac{x^2}4\cdot kt$ と読むと解でなく、分母の全部 $\frac{x^2}{4kt}$ と読めば解になるときは、後の読みで答える
fn slashed(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if !line.contains(['\'', '_']) && !line.contains("@diff(") {
        return Ok(None);
    }
    let Some(others) = super::elsewhere::slashes(line, sheet) else { return Ok(None) };
    let read = |sheet: &Sheet| -> Result<Option<(String, String, Vec<String>)>, String> {
        for step in [super::solutions::partial_as_written as Step, super::solutions::read_as_written, crate::textbook::motions::read_as_written] {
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

/// [`BEFORE`] のうち、[`LATER`] の答えと比べる段の番号: 超関数と特殊関数（ほかの新しい段の行は、後の段が読まない）。
/// [`LATER`] が「真」と答えられる行は、そちらの答え（範囲の条件や定義の名前が付く）を使う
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
const FIRST: &[Step] = &[crate::first_sight::forms::spelled, super::strict::read, crate::textbook::lettered_orders::read, crate::textbook::beta_letter::read, super::parametric::read, crate::textbook::bare_bounds::read, crate::complex_given::bare_partials::read, crate::complex_given::cross_ratio::read, crate::textbook::integer_counts::read];

/// 読んだ行の文・注・使った名前
type Told = (String, Vec<String>, Vec<String>);

thread_local! {
    static TOLD: RefCell<Vec<Told>> = const { RefCell::new(Vec::new()) };
}

/// 読む行のうち、先に読んだものの注と名前
pub(crate) fn told(rows: &[String]) -> Vec<Told> {
    TOLD.with(|t| t.borrow().iter().filter(|x| rows.iter().any(|r| r.trim() == x.0)).cloned().collect())
}

/// 先に読んだ行の注を忘れる。ほかの文を途中で入れると（[`crate::generic::install`]）[`open`] が忘れるので、入れる手間を省いた道でも同じにする
pub(crate) fn forget() {
    TOLD.with(|t| t.borrow_mut().clear());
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

/// 「決められません」の答えか。Some(true) は、読めない条件があるとき
fn undecided(new: &str) -> Option<bool> {
    let a = super::answered(new)?;
    a.kind.starts_with("真か偽か、この方法では決められません").then(|| ["条件として読めないもの", "この式の判定に使えない"].iter().any(|w| a.kind.contains(w)))
}

/// 「決められません」の代わりに使える答えか: 真か偽（`blind` なら真だけ）
fn surer(new: &str, blind: bool) -> bool {
    super::answered(new).is_some_and(|a| a.kind.contains("（真）") || !blind && a.kind.contains("（偽）"))
}

/// 調べるとき（`GP_STEPS=1` の、確かめ用の組み立て）だけ、どの段が答えたかを出す
#[cfg(all(debug_assertions, not(target_arch = "wasm32")))]
fn trace(at: usize, row: &str, new: &str) {
    if std::env::var_os("GP_STEPS").is_some() {
        eprintln!("段 {at}: {row} → {}", super::answered(new).map_or_else(|| new.to_string(), |a| a.kind));
    }
}
#[cfg(not(all(debug_assertions, not(target_arch = "wasm32"))))]
fn trace(_: usize, _: &str, _: &str) {}

/// この段より前に答えた行の注と、使った名前
pub(super) fn told_with(row: &str, notes: Vec<String>, names: Vec<String>) {
    TOLD.with(|t| t.borrow_mut().push((row.trim().into(), notes, names)));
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

/// 決めていない行列の 2 次式の勾配 $\nabla_x(x^{\mathsf T}Ax)=(A+A^{\mathsf T})x$。行列の文字の文に直す段より先に読む（[`crate::generic::install`] が呼ぶ）
pub(crate) fn gradients(src: &str, rows: &mut [String], params: &Params) -> Result<(), String> {
    if !rows.iter().any(|r| r.trim_start().starts_with("@bdiff(") || r.trim_start().starts_with("@grad ")) {
        return Ok(());
    }
    let lines: Vec<String> = src.lines().map(|l| l.trim().to_string()).collect();
    for row in rows.iter_mut() {
        let sheet = Sheet::new(params, &lines, std::slice::from_ref(row));
        let mut notes = Vec::new();
        if let Some(new) = crate::textbook::quadratic_gradients::read(row, &sheet, &mut notes)? {
            TOLD.with(|t| t.borrow_mut().push((new.trim().into(), notes, Vec::new())));
            *row = new;
        }
    }
    Ok(())
}

/// 読む行を書き換える。一覧の行 `src` が変わったときだけ、その文を返す
pub(crate) fn open(src: &str, rows: &mut [String], params: &Params) -> Read {
    if let Some(own) = rows.first() {
        crate::textbook::letter_conditions::note(src, own);
    }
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
    let listed: Vec<String> = src.lines().map(|l| l.trim().to_string()).filter(|l| !crate::consistent::whole(l)).collect();
    let mine = super::elsewhere::own_line(&listed, rows);
    for k in 0..rows.len() {
        let mut row = rows[k].trim().to_string();
        if row.is_empty() || super::answered(&row).is_some() || crate::judge::endless_iffs(&row) || crate::textbook::vector_rules::polar_list(&row, &listed) {
            continue;
        }
        // 一覧の中の自分の行は、書き直した文にそろえる（自分の主張を、条件の行と読まない）
        let own = mine.map_or(&row, |k| &listed[k]).clone();
        let places: Vec<usize> = (0..listed.len()).filter(|k| listed[*k] == own).collect();
        let mut lines = listed.clone();
        let follow = |lines: &mut Vec<String>, row: &str| places.iter().for_each(|k| lines[*k] = row.trim().into());
        follow(&mut lines, &row);
        // 番号で書いた偏微分は、引数の名前で
        if let Some(whole) = super::numbered::read(&row, &Sheet::new(params, &lines, std::slice::from_ref(&rows[k])), &mut Vec::new())? {
            rows[k] = whole.clone();
            row = whole;
        }
        follow(&mut lines, &row);
        // 略した引数を補ってから、ほかの段へ
        if let Some(whole) = super::bare::read(&row, &Sheet::new(params, &lines, std::slice::from_ref(&rows[k])), &mut Vec::new())? {
            rows[k] = whole.clone();
            row = whole;
        }
        follow(&mut lines, &row);
        if super::alone::off() {
            continue;
        }
        let given = row.clone();
        // 一覧の写しは、行が変わるまで次の段でも使う
        let mut held: Option<Sheet> = None;
        for (at, step) in FIRST.iter().enumerate() {
            let sheet = held.take().unwrap_or_else(|| Sheet::new(params, &lines, std::slice::from_ref(&rows[k])));
            let mut notes = Vec::new();
            super::USED.with(|u| u.borrow_mut().clear());
            let Some(new) = super::step_times::step("FIRST", at, || step(&row, &sheet, &mut notes))? else {
                held = Some(sheet);
                continue;
            };
            trace(1000, &row, &new);
            let names = super::reached(super::USED.take(), &sheet);
            TOLD.with(|t| t.borrow_mut().push((new.trim().into(), notes, names)));
            drop(sheet);
            held = None;
            rows[k] = new.trim().into();
            row = rows[k].clone();
            if super::answered(&row).is_none() {
                follow(&mut lines, &row);
            }
        }
        let claims = |row: &str| -> &[Step] {
            let defines = function_head(row) || crate::implicit_maps::fragment() || row.contains(":⇔") || row.contains(":=") || row.contains('≔');
            if defines { &[] } else { CLAIMS }
        };
        if super::answered(&row).is_some() {
            super::alone::collect(&given, &Sheet::new(params, &lines, std::slice::from_ref(&given)), &[("FIRST", FIRST), ("BEFORE", BEFORE), ("CLAIMS", claims(&given)), ("STEPS", STEPS), ("LATER", LATER)]);
            continue;
        }
        let sheet = held.take().unwrap_or_else(|| Sheet::new(params, &lines, std::slice::from_ref(&rows[k])));
        super::alone::collect(&row, &sheet, &[("BEFORE", BEFORE), ("CLAIMS", claims(&row)), ("STEPS", STEPS), ("LATER", LATER)]);
        // 「決められません」は控えにして、後の段に続きを聞く
        let mut spare: Option<(String, Vec<String>, Vec<String>)> = None;
        let lists = [("BEFORE", BEFORE), ("CLAIMS", claims(&row)), ("STEPS", STEPS), ("LATER", LATER)];
        for (at, (list, k_in, step)) in lists.into_iter().flat_map(|(list, steps)| steps.iter().enumerate().map(move |(k, s)| (list, k, s))).enumerate() {
            let mut notes = Vec::new();
            super::USED.with(|u| u.borrow_mut().clear());
            let new = match crate::textbook::letter_rows::aside(|| super::step_times::step(list, k_in, || step(&row, &sheet, &mut notes))) {
                Err(e) if spare.is_none() => return Err(e),
                new => new.ok().flatten(),
            };
            let Some(new) = new else { continue };
            trace(at, &row, &new);
            if [DISTRIBUTIONS, SPECIAL].contains(&at) && crate::textbook::letter_rows::aside(|| kept(&new, LATER, &row, &sheet)) {
                continue;
            }
            let names = super::reached(super::USED.take(), &sheet);
            match (undecided(&new), &spare) {
                (Some(_), None) => {
                    spare = Some((new, notes, names));
                    continue;
                }
                (Some(_), _) => continue,
                // 読めない条件があると言った段の後では、条件を使わなくても成り立つ「真」だけ
                (None, Some((held, ..))) if !surer(&new, undecided(held) == Some(true)) => continue,
                _ => {}
            }
            spare = None;
            TOLD.with(|t| t.borrow_mut().push((new.trim().into(), notes, names)));
            rows[k] = new;
            break;
        }
        if let Some((new, notes, names)) = spare {
            TOLD.with(|t| t.borrow_mut().push((new.trim().into(), notes, names)));
            rows[k] = new;
        }
    }
    Ok(None)
}
