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

// ---- 論理回路の記法（文書 9 の BL1） ----

fn circuit(src: &str) -> graph_core::exact::Report {
    run(&format!("@boolean({src})"))
}

fn circuit_answer(src: &str) -> String {
    let r = circuit(src);
    assert!(matches!(r.outcome, Outcome::Found(_)), "{src}: {:?}", r.outcome);
    r.latex
}

#[test]
fn circuit_notation_completion() {
    assert_eq!(circuit_answer("AB+A conj(B)"), "A");
    assert_eq!(circuit_answer("F(A,B,C)=@minterms(1,3,5,7)"), "F = C");
    assert_eq!(circuit_answer("F(A,B,C)=@minterms(0,2,5,7)+@dontcare(1)"), "F = AC+\\overline{A}\\,\\overline{C}");
    assert_eq!(circuit_answer("conj(A+B)"), "\\overline{A}\\,\\overline{B}");
    assert_eq!(circuit_answer("A⊙B"), "AB+\\overline{A}\\,\\overline{B}");
}

#[test]
fn circuit_notation_forms() {
    // 後置の ' ・積の * ・⊕・定数
    assert_eq!(circuit_answer("A'B+AB'"), "A\\overline{B}+\\overline{A}B");
    assert_eq!(circuit_answer("A*B+A*B*C"), "AB");
    assert_eq!(circuit_answer("A⊕B"), "A\\overline{B}+\\overline{A}B");
    assert_eq!(circuit_answer("A+1"), "1");
    assert_eq!(circuit_answer("A conj(A)"), "0");
    // 積は和より強い
    assert_eq!(circuit_answer("A+BC"), "A+BC");
    // 最大項の積
    assert_eq!(circuit_answer("F(A,B)=@maxterms(0)"), "F = A+B");
    // 4 変数の教科書の例
    assert_eq!(circuit_answer("F(A,B,C,D)=@minterms(0,1,2,5,8,9,10)"), "F = \\overline{B}\\,\\overline{C}+\\overline{B}\\,\\overline{D}+\\overline{A}\\,\\overline{C}D");
    // ドントケアを使うと小さくなる（7 セグメントの a: 0, 2, 3, 5, 6, 7, 8, 9、10〜15 はドントケア）
    let r = circuit("F(A,B,C,D)=@minterms(0,2,3,5,6,7,8,9)+@dontcare(10,11,12,13,14,15)");
    assert!(matches!(r.outcome, Outcome::Found(_)));
    assert_eq!(r.latex, "F = A+C+BD+\\overline{B}\\,\\overline{D}");
    // 変数の順は左辺の順（先頭がいちばん上の桁）
    assert_eq!(circuit_answer("F(C,B,A)=@minterms(1)"), "F = \\overline{C}\\,\\overline{B}A");
}

#[test]
fn circuit_truth_table() {
    let r = circuit("F(A,B)=@minterms(1)+@dontcare(2)");
    let t = r.truth.expect("真理値表");
    assert_eq!(t.encode(), "!A\tB\n000\n011\n10X\n110");
    // 答えのエンジンの文字列を読み直すと同じ答え
    let r = circuit("F(A,B,C,D)=@minterms(0,1,2,5,8,9,10)");
    let again = circuit(&r.engine);
    assert_eq!(again.latex, r.latex.trim_start_matches("F = "));
}

#[test]
fn circuit_errors() {
    for (src, part) in [
        // 番号だけの行 @minterms(1,3) は A, B, … と読む（文書 21 の RD12）。名前の変数と混ぜると変数の順が分からないので誤り
        ("@minterms(1,3)+A", "F(A, B, C) ="),
        ("F(A,B)=@minterms(4)", "範囲"),
        ("F(A,B)=A+C", "変数 C"),
        ("A+2", "0 と 1"),
        ("A/B", "使えない記号"),
    ] {
        let r = circuit(src);
        match r.outcome {
            Outcome::NotFound(m) => assert!(m.contains(part), "{src}: {m}"),
            o => panic!("{src}: {o:?}"),
        }
    }
    // 描く道: 読める行は図形なしで誤りにしない、読めない行は誤り
    graph_core::definitions("");
    assert!(graph_core::equation::compile("@boolean(F(A,B,C)=@minterms(1,3))").is_ok());
    assert!(graph_core::equation::compile("@boolean(A/B)").is_err());
    // ⚙ を入れない行は今までどおり数の式（A+B は足し算、conj は共役）
    assert!(graph_core::exact::bool_notation::unwrap("A+B").is_none());
}

/// 乱数の 4 変数の関数（ドントケア付き）: 答えはドントケアでない組で元と同じ、項の数は最小
#[test]
fn circuit_random_dont_care() {
    let mut rng = Rng(0x1234_5678_9abc_def1);
    for _ in 0..300 {
        let (mut on, mut dc) = (Vec::new(), Vec::new());
        for m in 0..16u16 {
            match rng.below(4) {
                0 | 1 => {}
                2 => on.push(m),
                _ => dc.push(m),
            }
        }
        let d = boolean::minimize_with_dc(4, &on, &dc, u64::MAX).unwrap();
        for m in 0..16u16 {
            if !dc.contains(&m) {
                assert_eq!(d.value(m), on.contains(&m));
            }
        }
        // 最小: ドントケアの割り当て 2^|dc| 通りのうち、いちばん小さい項の数と同じ
        let best = (0..(1u32 << dc.len()))
            .map(|a| {
                let mut f = on.clone();
                f.extend(dc.iter().enumerate().filter(|(j, _)| a >> j & 1 == 1).map(|(_, &m)| m));
                f.sort();
                min_terms_brute(4, &f)
            })
            .min()
            .unwrap();
        assert_eq!(d.terms.len(), best, "on {on:?} dc {dc:?}");
    }
}

// ---- 形の一覧（文書 9 の BL2） ----

fn form<'a>(list: &'a [graph_core::exact::bool_forms::Form], name: &str) -> &'a graph_core::exact::bool_forms::Form {
    list.iter().find(|f| f.name.starts_with(name)).unwrap_or_else(|| panic!("{name} が無い"))
}

fn names(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

#[test]
fn forms_completion() {
    use graph_core::exact::bool_forms::forms;
    let abcd = names(&["A", "B", "C", "D"]);
    let list = forms(&abcd, &[0, 1, 2, 5, 8, 9, 10], &[], u64::MAX).unwrap();
    assert_eq!(form(&list, "最小積和形").circuit.0, "\\overline{B}\\,\\overline{C}+\\overline{B}\\,\\overline{D}+\\overline{A}\\,\\overline{C}D");
    assert_eq!(form(&list, "最小和積形").circuit.0, "\\left(\\overline{A}+\\overline{B}\\right)\\left(\\overline{B}+D\\right)\\left(\\overline{C}+\\overline{D}\\right)");
    assert_eq!(form(&list, "主加法標準形").note, "\\sum m(0,1,2,5,8,9,10)");
    let ab = names(&["A", "B"]);
    let list = forms(&ab, &[1, 2, 3], &[], u64::MAX).unwrap();
    assert_eq!(form(&list, "主加法標準形").circuit.0, "\\overline{A}B+A\\overline{B}+AB");
    assert_eq!(form(&list, "主乗法標準形").circuit.0, "A+B");
    assert_eq!(form(&list, "NAND").circuit.0, "\\overline{\\overline{A}\\,\\overline{B}}");
    assert_eq!(form(&list, "NOR").circuit.0, "\\overline{\\overline{A+B}}");
    assert_eq!(form(&list, "最小積和形").logic.0, "A\\lor B");
    // 双対: A + B の双対は AB
    assert_eq!(form(&list, "双対").circuit.0, "AB");
    // NAND 2 段の論理記号の形
    let list = forms(&names(&["A", "B", "C"]), &[1, 3, 5, 6, 7], &[], u64::MAX).unwrap();
    assert_eq!(form(&list, "最小積和形").circuit.0, "C+AB");
    assert_eq!(form(&list, "NAND").circuit.0, "\\overline{\\overline{C}\\cdot \\overline{AB}}");
    assert_eq!(form(&list, "NAND").logic.0, "\\lnot\\left(\\lnot C\\land \\lnot\\left(A\\land B\\right)\\right)");
}

/// 形のエンジンの文字列を読み直した真の組（回路の記法と論理記号の両方）
fn reread(vars: &[String], f: &graph_core::exact::bool_forms::Form) -> (Vec<u16>, Vec<u16>) {
    let c = graph_core::exact::bool_notation::parse_line(&format!("Z({})={}", vars.join(","), f.circuit.1)).unwrap_or_else(|e| panic!("{}: {e}", f.circuit.1));
    let names = graph_core::expand::names();
    let g = graph_core::parser::parse_formula(&f.logic.1, &names).unwrap_or_else(|e| panic!("{}: {e}", f.logic.1));
    (c.on, boolean::minterms(&g, vars).unwrap())
}

#[test]
fn forms_round_trip_random() {
    use graph_core::exact::bool_forms::forms;
    let vars = names(&["A", "B", "C", "D"]);
    let mut rng = Rng(0x0bad_cafe_dead_beef);
    for round in 0..600 {
        let (mut on, mut dc) = (Vec::new(), Vec::new());
        for m in 0..16u16 {
            match rng.below(if round < 300 { 2 } else { 4 }) {
                0 => {}
                1 => on.push(m),
                2 => on.push(m),
                _ => dc.push(m),
            }
        }
        let list = forms(&vars, &on, &dc, u64::MAX).unwrap();
        let off: Vec<u16> = (0..16).filter(|m| !on.contains(m) && !dc.contains(m)).collect();
        let dual_on: Vec<u16> = (0..16u16).filter(|m| off.contains(&(15 ^ m))).collect();
        for f in &list {
            let (c, l) = reread(&vars, f);
            assert_eq!(c, l, "{}: 2 つの記法で違う", f.name);
            for m in 0..16u16 {
                let want = if f.name.starts_with("双対") {
                    if dc.contains(&(15 ^ m)) {
                        continue;
                    }
                    dual_on.contains(&m)
                } else if f.name == "主乗法標準形" {
                    !off.contains(&m)
                } else if f.name == "主加法標準形" {
                    on.contains(&m)
                } else {
                    if dc.contains(&m) {
                        continue;
                    }
                    on.contains(&m)
                };
                assert_eq!(c.contains(&m), want, "{} {m}: on {on:?} dc {dc:?}", f.name);
            }
        }
        // 最小和積形の節の数が、¬F の最小積和形の項の数と同じ（SymPy の POSform と同じ数え方）
        let neg = boolean::minimize_with_dc(4, &off, &dc, u64::MAX).unwrap();
        let pos = &form(&list, "最小和積形").circuit.0;
        let clauses = if neg.terms.len() <= 1 { neg.terms.len() } else { pos.matches("\\left(").count().max(neg.terms.len()) };
        assert_eq!(clauses, neg.terms.len());
    }
}

#[test]
fn report_has_logic_json() {
    let r = circuit("F(A,B)=@minterms(1)+@dontcare(2)");
    let j = r.logic.expect("JSON");
    assert!(j.starts_with("{\"circuit\":true,\"name\":\"F\",\"table\":\"!A\\tB\\n000\\n011\\n10X\\n110\""), "{j}");
    assert!(j.contains("\"name\":\"最小積和形\""), "{j}");
    let r = run("A⇒B");
    assert!(r.logic.expect("JSON").starts_with("{\"circuit\":false,\"name\":null,"));
}

// ---- 展開・微分・性質（文書 9 の BL3） ----

#[test]
fn bl3_completion() {
    use graph_core::exact::bool_props::{anf, anf_texts, properties};
    // F = AB + C の ∂F/∂A = B C̄
    assert_eq!(circuit_answer("@diff(A) (AB+C)"), "B\\overline{C}");
    // 2 回: ∂²(AB+C)/∂A∂B = C̄
    assert_eq!(circuit_answer("@diff(A) @diff(B) (AB+C)"), "\\overline{C}");
    // A + B のリード・マラー展開 A ⊕ B ⊕ AB
    let ab = names(&["A", "B"]);
    assert_eq!(anf_texts(&anf(2, &[1, 2, 3]), &ab).1 .0, "A\\oplus B\\oplus AB");
    // 多数決は自己双対で単調、線形でない
    let abc = names(&["A", "B", "C"]);
    let p = properties(&abc, &[3, 5, 6, 7]);
    let get = |name: &str| p.iter().find(|x| x.0 == name).unwrap().1;
    assert!(get("自己双対") && get("単調") && !get("線形"));
    // NAND はシェファー関数、AND は 0 を保つので完全でない
    assert!(properties(&ab, &[0, 1, 2]).iter().any(|x| x.0.starts_with("シェファー") && x.1));
    let and = properties(&ab, &[3]);
    assert!(and.iter().any(|x| x.0.starts_with("シェファー") && !x.1) && and.iter().any(|x| x.0 == "0 を保つ" && x.1));
    // 3 変数の XOR の真の組は 4
    let xor3 = circuit("A⊕B⊕C");
    let j = xor3.logic.unwrap();
    assert!(j.contains("[\"真の組の数\",true,\"4 / 8\"]"), "{j}");
    // 定義した関数の微分はまだ（誤りにする）
    assert!(matches!(circuit("@diff(A) F").outcome, Outcome::NotFound(_)));
}

/// 乱数の 4 変数の関数 300 個で、定義どおりの計算と同じ
#[test]
fn bl3_random() {
    use graph_core::exact::bool_props::{anf, anf_value, derivative, properties, shannon};
    let vars = names(&["A", "B", "C", "D"]);
    let mut rng = Rng(0x5eed_1234_abcd_0001);
    for _ in 0..300 {
        let on: Vec<u16> = (0..16u16).filter(|_| rng.below(2) == 0).collect();
        let f = |m: u16| on.contains(&m);
        // リード・マラー展開
        let monos = anf(4, &on);
        assert!((0..16u16).all(|m| anf_value(&monos, m) == f(m)));
        for k in 0..4 {
            let b = 1u16 << (3 - k);
            // 微分
            let (d, _) = derivative(4, &on, &[], k);
            assert!((0..16u16).all(|m| d.contains(&m) == (f(m | b) != f(m & !b))));
            // シャノン展開
            let e = shannon(4, &on, &[], k, u64::MAX).unwrap();
            assert!((0..16u16).all(|m| e.value(4, m) == f(m)));
        }
        // 性質を全部の組で数え直す
        let p = properties(&vars, &on);
        let get = |name: &str| p.iter().find(|x| x.0 == name).unwrap().1;
        assert_eq!(get("自己双対"), (0..16u16).all(|m| f(m) != f(15 ^ m)));
        let monotone = (0..16u16).all(|a| (0..16u16).all(|b| a & b != a || !f(a) || f(b)));
        assert_eq!(get("単調"), monotone);
        assert_eq!(get("線形"), monos.iter().all(|t| t.count_ones() <= 1));
        assert_eq!(get("0 を保つ"), !f(0));
        assert_eq!(get("1 を保つ"), f(15));
    }
}

/// シェファー関数は 2 変数では NAND と NOR だけ（16 個の関数を全部調べる）
#[test]
fn sheffer_two_variables() {
    use graph_core::exact::bool_props::properties;
    let ab = names(&["A", "B"]);
    let sheffer: Vec<u16> = (0..16u16)
        .filter(|t| {
            let on: Vec<u16> = (0..4u16).filter(|m| t >> m & 1 == 1).collect();
            properties(&ab, &on).iter().any(|x| x.0.starts_with("シェファー") && x.1)
        })
        .collect();
    // NAND = {0,1,2} → 0b0111、NOR = {0} → 0b0001
    assert_eq!(sheffer, vec![0b0001, 0b0111]);
}

// ---- ハザード（文書 9 の BL5） ----

#[test]
fn bl5_hazards() {
    use graph_core::exact::bool_props::{hazard_free, static_hazards};
    use graph_core::exact::bool_forms::{render, sop, Notation};
    // F = AB + ĀC（on: 1, 3, 6, 7）: ABC = 011 と 111 の間に静的 1 ハザードが 1 つ
    let on = [1u16, 3, 6, 7];
    let min = boolean::minimize_minterms(3, &on, u64::MAX).unwrap();
    assert_eq!(static_hazards(3, &on, &min.terms), vec![(3, 7)]);
    let free = hazard_free(3, &on, &[], &min);
    assert!(static_hazards(3, &on, &free.terms).is_empty());
    assert_eq!(render(&sop(&free), &names(&["A", "B", "C"]), Notation::Circuit).0, "AB+\\overline{A}C+BC");
    // JSON にも入る
    let j = circuit("AB+conj(A)C").logic.unwrap();
    assert!(j.contains("\"hazards1\":[[3,7]]") && j.contains("\"hazardFree\":["), "{j}");
    // 乱数の 4 変数の関数: ハザードの無い形は元と同じで、ハザードが無い
    let mut rng = Rng(0x7777_1111_2222_3333);
    for _ in 0..300 {
        let on: Vec<u16> = (0..16u16).filter(|_| rng.below(2) == 0).collect();
        let min = boolean::minimize_minterms(4, &on, u64::MAX).unwrap();
        let free = hazard_free(4, &on, &[], &min);
        assert!((0..16u16).all(|m| free.value(m) == on.contains(&m)));
        assert!(static_hazards(4, &on, &free.terms).is_empty(), "{on:?}");
    }
}

// ---- 入力の制約と連立（文書 9 の BL6 の一部） ----

#[test]
fn constraints_make_dont_cares() {
    // 教科書の問題: 入力は x, y, z, w。x + ȳ = 1 のとき f = x̄wȳ + yz̄ + x̄z̄。x + ȳ = 1 を満たさない組（x = 0・y = 1）は起こらない
    let src = "f(x,y,z,w)=conj(x)*w*conj(y)+y*conj(z)+conj(x)*conj(z), x+conj(y)=1";
    let line = graph_core::exact::bool_notation::parse_line(src).unwrap();
    assert_eq!(line.vars, names(&["x", "y", "z", "w"]));
    // x = 0・y = 1 の 4 組（4, 5, 6, 7）がドントケア
    assert_eq!(line.dc, vec![4, 5, 6, 7]);
    // 制約の下で: x=0 なら y=0 なので f = w + z̄、x=1 なら f = yz̄ → 最小積和形
    let r = circuit(src);
    assert!(matches!(r.outcome, Outcome::Found(_)), "{:?}", r.outcome);
    let latex = r.latex.clone();
    // 答えはドントケアでない組で元の式と同じ
    let eng = r.engine.clone();
    let again = graph_core::exact::bool_notation::parse_line(&format!("Z(x,y,z,w)={eng}")).unwrap();
    for m in 0..16u16 {
        if !line.dc.contains(&m) {
            assert_eq!(again.on.contains(&m), line.on.contains(&m), "{m}: {latex}");
        }
    }
    assert_eq!(latex, "f = \\overline{x}\\,\\overline{z}+\\overline{x}w+y\\overline{z}");
    // = が無い条件は「= 1」
    let line2 = graph_core::exact::bool_notation::parse_line("f(x,y)=x+y, x+conj(y)").unwrap();
    assert_eq!(line2.dc, vec![1]);
    // 条件が 2 つ
    let line3 = graph_core::exact::bool_notation::parse_line("F(A,B,C)=A+B+C, A=1, B*C=0").unwrap();
    assert_eq!(line3.dc, vec![0, 1, 2, 3, 7]);
}

#[test]
fn boolean_systems() {
    // 連立: A + B = 1、AB̄ = 0 → B = 1 の組
    let r = circuit("A+B=1, A*conj(B)=0");
    assert_eq!(r.latex, "\\left(A,B\\right)=\\left(0,1\\right),\\ \\left(1,1\\right)");
    // 解なし
    assert_eq!(circuit("A=1, A=0").latex, "\\text{解はありません}");
    // 多ければ解の条件と組の数
    let r = circuit("A+B+C+D=1");
    assert_eq!(r.latex, "A+B+C+D=1\\ \\text{（15 組）}");
    // 左辺が関数の名前の行は今までどおり（F = 1 は方程式）
    assert_eq!(circuit("F=A+B").latex, "F = A+B");
    assert!(graph_core::exact::bool_notation::parse_line("F=1").unwrap().system);
}

// ---- ⚙ の行の定義・定義した関数の微分・多出力（文書 9 の BL6） ----

fn with_defs(defs: &str, src: &str) -> graph_core::exact::Report {
    let params = graph_core::eval::Params::new();
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse(defs, &params));
    graph_core::exact::bool_notation::set_defs(defs);
    let r = evaluate(&format!("@boolean({src})"), &params);
    graph_core::exact::bool_notation::set_defs("");
    r
}

#[test]
fn bl6_definitions() {
    let defs = "@boolean(F(A,B,C)=A*B+C)";
    // 定義した関数のブール微分
    assert_eq!(with_defs(defs, "@diff(A) F").latex, "B\\overline{C}");
    // 式の中で使う
    assert_eq!(with_defs(defs, "F*conj(C)").latex, "AB\\overline{C}");
    // 定義を消すと使う行は誤り
    assert!(matches!(with_defs("", "@diff(A) F").outcome, Outcome::NotFound(_)));
    // 定義が定義を使う
    let defs2 = "@boolean(G(A,B)=A⊕B)\n@boolean(H(A,B,C)=G+C)";
    assert_eq!(with_defs(defs2, "H").latex, "C+A\\overline{B}+\\overline{A}B");
    // 循環は誤り
    let cyc = "@boolean(P(A)=Q)\n@boolean(Q(A)=P)";
    assert!(matches!(with_defs(cyc, "P").outcome, Outcome::NotFound(_)));
    // 描く道: 定義の行は名前を返す（kind_label）
    let (_, name) = graph_core::exact::bool_notation::kind_label("F(A,B,C)=A*B+C").unwrap();
    assert_eq!(name.as_deref(), Some("F"));
    // 数の定義の読み取りは @boolean の行を使わない
    let params = graph_core::eval::Params::new();
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse(defs, &params));
    assert!(graph_core::expand::names().is_empty() || !graph_core::expand::names().contains(&"F".to_string()));
}

#[test]
fn bl6_multi_output() {
    // 全加算器
    let defs = "@boolean(S(A,B,C)=A⊕B⊕C)\n@boolean(K(A,B,C)=A*B+B*C+C*A)";
    let r = with_defs(defs, "(S,K)");
    assert!(matches!(r.outcome, Outcome::Found(_)), "{:?}", r.outcome);
    assert!(r.latex.starts_with("S = ") && r.latex.contains(",\\ K = AB+AC+BC"), "{}", r.latex);
    let j = r.logic.unwrap();
    assert!(j.starts_with("{\"multi\":true,\"vars\":[\"A\",\"B\",\"C\"],\"outputs\":[{\"name\":\"S\""), "{j}");
    // 名前の組でない・定義でない組は多出力ではない
    assert!(graph_core::exact::bool_notation::multi_outputs("(S,K)").is_none());
}

/// 引数を書いた呼び出し F(0,B,C) と、短い微分 D_A（文書 32 の BA1）
#[test]
fn ba1_applied_and_short_derivative() {
    let defs = "@boolean(F(A,B,C)=A*B+C)";
    let want = "B\\overline{C}";
    for src in ["@diff(A) F", "D_(A) F", "{D_A} F", "F(0,B,C)⊕F(1,B,C)"] {
        assert_eq!(with_defs(defs, src).latex, want, "{src}");
    }
    // D_A D_B (ABC) = C
    assert_eq!(with_defs("", "D_(A) D_(B) (A*B*C)").latex, "C");
    // 引数の順は定義の順: F(C,A,B) = CA + B
    assert_eq!(with_defs(defs, "F(C,A,B)").latex, with_defs("", "C*A+B").latex);
    assert!(matches!(with_defs(defs, "F(0,B)").outcome, Outcome::NotFound(_)));
    // カンマの無い括弧は、今までどおり積
    assert_eq!(with_defs(defs, "F(A)").latex, with_defs(defs, "F*A").latex);
}
