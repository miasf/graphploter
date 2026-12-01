//! 命題論理の式の簡約と真理値表（計画 `docs/plan-exact-areas.md` の DM3）

use graph_core::exact::boolean::{self, Implicant};
use graph_core::exact::{evaluate, Outcome};
use graph_core::parser::{Formula, SetE};
use std::collections::HashSet;

fn run(src: &str) -> graph_core::exact::Report {
    let params = graph_core::eval::Params::new();
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse("", &params));
    evaluate(src, &params)
}

fn answer(src: &str) -> String {
    let r = run(src);
    assert!(matches!(r.outcome, Outcome::Found(_)), "{src}: {:?}", r.outcome);
    r.latex
}

#[test]
fn completion_examples() {
    assert_eq!(answer("(A∧B)∨(A∧¬B)"), "A");
    assert_eq!(answer("¬(A∨B)∨(¬A∧B)"), "\\lnot A");
}

#[test]
fn textbook_forms() {
    // 含意・同値・恒真・恒偽
    assert_eq!(answer("A⇒B"), "\\lnot A\\lor B");
    assert_eq!(answer("(A⇒B)⇔(¬B⇒¬A)"), "\\top");
    assert_eq!(answer("A∧¬A"), "\\bot");
    assert_eq!(answer("A∨¬A"), "\\top");
    // ド・モルガン・分配・吸収
    assert_eq!(answer("¬(A∧B)"), "\\lnot A\\lor \\lnot B");
    assert_eq!(answer("A∨(A∧B)"), "A");
    assert_eq!(answer("(A∨B)∧(A∨C)"), "A\\lor \\left(B\\land C\\right)");
    // XOR は 2 項（これ以上小さくならない）
    assert_eq!(answer("A⊕B"), "\\left(A\\land \\lnot B\\right)\\lor \\left(\\lnot A\\land B\\right)");
    // 小文字の名前・添字
    assert_eq!(answer("p∧(p⇒q)"), "p\\land q");
    assert_eq!(answer("p_1∨¬p_1∧p_2"), "p_{1}\\lor p_{2}");
    // ⊤・⊥
    assert_eq!(answer("A∧⊤"), "A");
}

#[test]
fn truth_table() {
    let r = run("A⇒B");
    let t = r.truth.expect("真理値表");
    assert_eq!(t.vars, vec!["A", "B"]);
    // T を先に: TT → T、TF → F、FT → T、FF → T
    assert_eq!(t.values, vec![true, false, true, true]);
    assert_eq!(t.encode(), "A\tB\nTTT\nTFF\nFTT\nFFT");
    // 「行に追加」のエンジンの文字列は、もう一度読むと同じ答え
    assert_eq!(answer(&r.engine), r.latex);
}

#[test]
fn not_propositional() {
    // 集合の記号・関係を含む行、定義された集合を使う行は、今までどおり（厳密値の道は論理式として扱わない）
    for src in ["A∪B", "x>0∧y>0", "x"] {
        let r = run(src);
        assert!(r.truth.is_none(), "{src}");
    }
    // 変数が 9 個は扱わない
    let r = run("A∧B∧C∧D∧E∧F∧G∧H∧I");
    assert!(matches!(r.outcome, Outcome::NotFound(_)), "{:?}", r.outcome);
    // 8 個は扱う（パリティは 128 項）
    let r = run("A⊕B⊕C⊕D⊕E⊕F⊕G⊕H");
    assert!(matches!(r.outcome, Outcome::Found(_)), "{:?}", r.outcome);
    assert_eq!(r.engine.matches('∨').count(), 127);
}

#[test]
fn plot_path_has_no_error() {
    graph_core::definitions("");
    assert!(graph_core::equation::compile("(A∧B)∨(A∧¬B)").is_ok());
    assert!(graph_core::equation::compile("p⇒q").is_ok());
    // 集合の式は今までどおり（定義されていない集合はエラー）
    assert!(graph_core::equation::compile("A∪B").is_err());
}

/// 疑似乱数（xorshift）
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

const VARS: [&str; 4] = ["A", "B", "C", "D"];

fn random_formula(rng: &mut Rng, depth: u32) -> Formula {
    if depth == 0 || rng.below(4) == 0 {
        return match rng.below(20) {
            0 => Formula::True,
            1 => Formula::False,
            _ => Formula::Set(SetE::Named(VARS[rng.below(4) as usize].into())),
        };
    }
    let op = rng.below(8);
    let mut sub = || Box::new(random_formula(rng, depth - 1));
    match op {
        0 => Formula::Not(sub()),
        1 => Formula::And(vec![*sub(), *sub()]),
        2 => Formula::Or(vec![*sub(), *sub()]),
        3 => Formula::Xor(sub(), sub()),
        4 => Formula::Iff(sub(), sub()),
        5 => Formula::Implies(sub(), sub()),
        6 => Formula::Nand(sub(), sub()),
        _ => Formula::Nor(sub(), sub()),
    }
}

/// 項の数の最小を、別の方法で求める: 関数に含まれる項（主項に限らない）を全部並べ、覆った組の集合の幅優先探索
fn min_terms_brute(n: usize, on: &[u16]) -> usize {
    let full: u32 = on.iter().map(|&m| 1u32 << m).fold(0, |a, b| a | b);
    if full == 0 {
        return 0;
    }
    // 項 = 各変数が 肯定・否定・無し（3^n 通り）
    let mut implicants = Vec::new();
    for code in 0..3u32.pow(n as u32) {
        let (mut c, mut bits, mut mask) = (code, 0u16, 0u16);
        for k in 0..n {
            let b = 1u16 << (n - 1 - k);
            match c % 3 {
                0 => bits |= b,
                1 => {}
                _ => mask |= b,
            }
            c /= 3;
        }
        let t = Implicant { bits, mask };
        let set: u32 = (0..(1u16 << n)).filter(|&m| m & !t.mask == t.bits).map(|m| 1u32 << m).fold(0, |a, b| a | b);
        if set & !full == 0 {
            implicants.push(set);
        }
    }
    let mut layer: HashSet<u32> = HashSet::from([0]);
    for size in 1.. {
        let mut next = HashSet::new();
        for &s in &layer {
            for &t in &implicants {
                let u = s | t;
                if u == full {
                    return size;
                }
                next.insert(u);
            }
        }
        layer = next;
    }
    unreachable!()
}

#[test]
fn random_four_variables() {
    let vars: Vec<String> = VARS.iter().map(|s| s.to_string()).collect();
    let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
    let mut kinds = HashSet::new();
    for _ in 0..1000 {
        let f = random_formula(&mut rng, 5);
        let on = boolean::minterms(&f, &vars).unwrap();
        let d = boolean::minimize_minterms(4, &on, u64::MAX).unwrap();
        // 真理値表が元と同じ
        for m in 0..16u16 {
            assert_eq!(d.value(m), on.contains(&m), "{f:?}");
        }
        // 木に戻した式の真理値表も同じ
        let g = boolean::to_formula(&d, &vars);
        let on2 = boolean::minterms(&g, &vars).unwrap();
        assert_eq!(on, on2);
        // 項の数が最小
        assert_eq!(d.terms.len(), min_terms_brute(4, &on), "{f:?}");
        kinds.insert(on);
    }
    // 乱数の式がいろいろな関数になっている（偏りの確かめ）
    assert!(kinds.len() > 200, "関数の種類が {} しかない", kinds.len());
}

/// 変数 8 個の乱数の真理値表（いちばん難しい形）も、既定の予算の中で最小の形が出る
#[test]
fn random_eight_variables() {
    let mut rng = Rng(0x2545_f491_4f6c_dd1d);
    let start = std::time::Instant::now();
    for _ in 0..30 {
        let on: Vec<u16> = (0..256u16).filter(|_| rng.below(2) == 0).collect();
        let d = boolean::minimize_minterms(8, &on, graph_core::exact::DEFAULT_WORK * 20).expect("予算の中で終わる");
        for m in 0..256u16 {
            assert_eq!(d.value(m), on.binary_search(&m).is_ok());
        }
    }
    println!("変数 8 個の乱数 30 個: {:.3} s", start.elapsed().as_secs_f64());
}
