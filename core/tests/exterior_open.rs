//! 外積代数の、断っていた所（文書 40 の EX7）: 大きさ・次数が文字のままの答え、条件つきの ∃、列の組を動かす和、文字の行列の逆行列・固有値、図、双対の基底の順。
//! 答えは手計算。式は計算エンジンの文（latexToText の出力）
//!
//! 流すのは `cd core && cargo nextest run --cargo-profile fasttest -E 'binary(exterior_open)' < /dev/null`

use graph_core::equation::{Plot, Space};
use graph_core::eval::Params;
use graph_core::views::{look, Look};
use num_complex::Complex64;

#[derive(Clone)]
struct Page {
    rows: Vec<String>,
    params: Params,
}

fn page(rows: &str) -> Page {
    Page { rows: rows.split(";;").map(|r| r.trim().to_string()).filter(|r| !r.is_empty()).collect(), params: Params::new() }
}

impl Page {
    fn with(mut self, name: &str, v: f64) -> Page {
        self.params.insert(name.into(), Complex64::new(v, 0.0));
        self
    }

    fn try_look(&self, row: &str) -> Result<Look, String> {
        let mut r = [row.to_string()];
        let mut rows = self.rows.clone();
        rows.push(row.to_string());
        let _d = graph_core::generic::install(&rows.join("\n"), &mut r, &self.params)?;
        look(&r[0], &self.params, &Space::standard(), [-6.0, 6.0, -6.0, 6.0, -6.0, 6.0], true, "")
    }

    #[track_caller]
    fn look(&self, row: &str) -> Look {
        self.try_look(row).unwrap_or_else(|e| panic!("{row}: {e}"))
    }

    /// 種類の文と注の全部
    #[track_caller]
    fn all(&self, row: &str) -> String {
        let l = self.look(row);
        let notes = if let Plot::Scene(s) = &l.plot { s.notes.join(" / ") } else { String::new() };
        format!("{} / {notes}", l.kind)
    }

    /// 厳密値（LaTeX。空白と \left などを除く）
    #[track_caller]
    fn exact(&self, row: &str) -> String {
        let names: Vec<String> = self.params.keys().cloned().collect();
        let values: Vec<f64> = names.iter().flat_map(|n| [self.params[n].re, 0.0]).collect();
        let mut rows = self.rows.clone();
        rows.push(row.to_string());
        let r = graph_core::exact_eval(row, &rows.join("\n"), &names.join(","), &values, "", 0.0);
        assert!(r.status() == 1, "{row} の厳密値が出ない: {}", r.reason());
        self.look(row);
        r.latex().replace("\\left", "").replace("\\right", "").replace("\\,", "").replace(' ', "")
    }

    #[track_caller]
    fn holds(&self, row: &str) {
        let k = self.look(row).kind;
        assert!(k.starts_with("成り立つ（真）"), "{row}（{:?}）が真でない: {k}", self.rows);
    }

    #[track_caller]
    fn fails(&self, row: &str) {
        let k = self.look(row).kind;
        assert!(k.starts_with("成り立たない（偽）"), "{row}（{:?}）が偽でない: {k}", self.rows);
    }

    #[track_caller]
    fn refused(&self, row: &str, part: &str) {
        match self.try_look(row) {
            Ok(l) => panic!("{row} は断るはず: {}", l.kind),
            Err(e) => assert!(e.contains(part), "「{e}」に「{part}」が無い"),
        }
    }
}

#[track_caller]
fn has(text: &str, part: &str) {
    assert!(text.contains(part), "「{text}」に「{part}」が無い");
}

/// 大きさが文字の行列（上の三角・対角・下の三角の成分を、場合分けで）
fn family(entry: &str) -> String {
    format!("K_(n)=@matrixof(i,1,n;j,1,n)({entry})")
}

const SIGN: &str = "@cases(1,i<j;0,i=j;-1)";

// ---- 1. 文字 n の族 ----

#[test]
fn pfaffians_of_families() {
    // 上が 1: いつも 1。上が q^{j−i}: q^n。三重対角の上が c: c^n
    let p = page(&family(SIGN));
    assert_eq!(p.exact("{Pf}(K_(2n))"), "1");
    p.holds("{Pf}(K_(2n))=1");
    p.fails("{Pf}(K_(2n))=-1");
    p.fails("{Pf}(K_(2n))=n");
    p.holds("{Pf}(K_(2n))^(2)=@det K_(2n)");
    p.holds("{Pf}(K_(2n+2))={Pf}(K_(2n))");
    // 奇数次は 0。偶数と決まらない大きさは断る
    p.holds("{Pf}(K_(2n+1))=0");
    p.refused("{Pf}(K_(n))", "偶数次");
    let p = page(&family("@cases(q^(j-i),i<j;0,i=j;-q^(i-j))"));
    p.holds("{Pf}(K_(2n))=q^(n)");
    p.fails("{Pf}(K_(2n))=q^(2n)");
    let p = page("M_(m)=@matrixof(i,1,m;j,1,m)(@cases(c,j=i+1;-c,i=j+1;0))");
    p.holds("{Pf}(M_(2m))=c^(m)");
    p.fails("{Pf}(M_(2m))=c^(m+1)");
}

#[test]
fn low_rank_pfaffians_say_the_early_value() {
    // i−j は階数 2: 2×2 では −1、4×4 からは 0
    let p = page(&family("i-j"));
    let all = p.all("{Pf}(K_(2n))");
    has(&all, "階数は 2 以下");
    let r = graph_core::exact_eval("{Pf}(K_(2n))", &[family("i-j"), "{Pf}(K_(2n))".into()].join("\n"), "", &[], "", 0.0);
    assert_eq!(r.latex(), "0");
    p.fails("{Pf}(K_(2n))=0");
    p.holds("{Pf}(K_(2n))=0,n>=2");
    // 数の大きさは、外積代数の道で
    assert_eq!(p.exact("{Pf}(K_2)"), "-1");
    assert_eq!(p.exact("{Pf}(K_4)"), "0");
}

#[test]
fn a_symmetric_family_has_no_pfaffian() {
    page(&family("min(i,j)")).refused("{Pf}(K_(2n))", "交代行列");
    page(&family("@cases(i+j,i<j;0,i=j;-i-j)")).refused("{Pf}(K_(2n))", "規則が見つかりません");
}

#[test]
fn traces_of_a_fixed_degree() {
    // i−j: Σ_{i<j}(i−j)² = n²(n²−1)/12
    let p = page(&family("i-j"));
    p.holds("@tr{Lambda}^(2)K_(n)=n^(2)(n^(2)-1)/12");
    p.fails("@tr{Lambda}^(2)K_(n)=n^(2)(n^(2)+1)/12");
    p.holds("@tr{Lambda}^(3)K_(n)=0");
    p.fails("@tr{Lambda}^(2)K_(n)=0");
    // min(i,j): 2×2 は 1、3×3 は 1 + 2 + 2 = 5
    let p = page(&family("min(i,j)"));
    p.holds("@tr({Lambda}^(2)K_(n))=(n+2)(n+1)n(n-1)/24");
    p.fails("@tr{Lambda}^(2)K_(n)=(n+1)n(n-1)/6");
    p.holds("@tr{Lambda}^(1)K_(n)=@tr K_(n)");
    p.holds("@tr{Lambda}^(n)K_(n)=@det K_(n)");
    p.fails("@tr{Lambda}^(n)K_(n)=2@det K_(n)");
    assert_eq!(p.exact("@tr{Lambda}^(2)K_3"), "5");
    // 次数のスライダー
    let p = p.with("k", 2.0);
    p.holds("@tr{Lambda}^(k)K_(n)=(n+2)(n+1)n(n-1)/24");
    // 大きさのスライダー
    assert_eq!(page(&family("min(i,j)")).with("n", 3.0).exact("@tr{Lambda}^(2)K_(n)"), "5");
}

#[test]
fn traces_of_any_degree() {
    // I + J: (k+1)C(n,k)
    let p = page(&family("@cases(2,i=j;1)"));
    p.holds("@tr{Lambda}^(k)K_(n)=(k+1)nCr(n,k)");
    p.holds("(k+1)nCr(n,k)=@tr{Lambda}^(k)K_(n)");
    // (k+1)C(n,k) = C(n,k) + nC(n−1,k−1)
    p.holds("@tr{Lambda}^(k)K_(n)=nCr(n,k)+n*nCr(n-1,k-1)");
    p.fails("@tr{Lambda}^(k)K_(n)=nCr(n,k)");
    p.fails("@tr{Lambda}^(k)K_(n)=k*nCr(n,k)+1");
    assert_eq!(p.exact("@tr{Lambda}^(k)K_(n)"), "\\binom{n}{k}(k+1)");
    // 三角で、対角が 3
    let p = page("U_(m)=@matrixof(i,1,m;j,1,m)(@cases(3,i=j;i+j,i<j;0))");
    p.holds("@tr{Lambda}^(p)U_(m)=3^(p)nCr(m,p)");
    p.fails("@tr{Lambda}^(p)U_(m)=3^(m)nCr(m,p)");
    // 階数 2 のもの: 次数ごとの表
    let p = page(&family("i-j"));
    let e = p.exact("@tr{Lambda}^(k)K_(n)");
    has(&e, "k\\ge3");
    // 確かめただけのことは、真と言わない（min(i,j) は C(n+k, 2k)）
    let k = page(&family("min(i,j)")).look("@tr{Lambda}^(k)K_(n)=nCr(n+k,2k)").kind;
    has(&k, "どの n, k でもとは言えません");
    page(&family("min(i,j)")).fails("@tr{Lambda}^(k)K_(n)=nCr(n+k,2k+1)");
    page(&family("min(i,j)")).refused("@tr{Lambda}^(k)K_(n)", "k を 2 などの数に");
}

#[test]
fn a_matrix_of_minors_needs_a_size() {
    let p = page(&family("i-j"));
    p.refused("{Lambda}^(2)K_(n)", "トレース");
    p.look("{Lambda}^(2)K_4");
}

// ---- 1b. 次数が文字のままの等式 ----

#[test]
fn swapping_elements_of_any_degree() {
    for space in ["V=ℝ^(n)", "V=ℝ^(5)", "V=ℝ^(3)"] {
        let p = page(space);
        p.holds("@forall({alpha}∈{Lambda}^(p)V)@forall({beta}∈{Lambda}^(q)V){alpha}∧{beta}=(-1)^(pq){beta}∧{alpha}");
        p.fails("@forall({alpha}∈{Lambda}^(p)V)@forall({beta}∈{Lambda}^(q)V){alpha}∧{beta}=(-1)^(p+q){beta}∧{alpha}");
        p.fails("@forall({alpha}∈{Lambda}^(p)V)@forall({beta}∈{Lambda}^(q)V){alpha}∧{beta}={beta}∧{alpha}");
        // 偶数次は、何とでも入れ替わる。3 次は q の偶奇だけ
        p.holds("@forall({alpha}∈{Lambda}^(2)V)@forall({beta}∈{Lambda}^(q)V){alpha}∧{beta}={beta}∧{alpha}");
        // ⇒ の文も同じ
        p.holds("{xi}∈{Lambda}^(k)V,{eta}∈{Lambda}^(m)V⇒{xi}∧{eta}=(-1)^(km){eta}∧{xi}");
        p.fails("{xi}∈{Lambda}^(k)V,{eta}∈{Lambda}^(m)V⇒{xi}∧{eta}=-(-1)^(km){eta}∧{xi}");
    }
    let p = page("V=ℝ^(n)");
    p.holds("@forall({alpha}∈{Lambda}^(3)V)@forall({beta}∈{Lambda}^(q)V){alpha}∧{beta}=(-1)^(q){beta}∧{alpha}");
    p.fails("@forall({alpha}∈{Lambda}^(3)V)@forall({beta}∈{Lambda}^(q)V){alpha}∧{beta}={beta}∧{alpha}");
}

#[test]
fn three_elements_and_powers() {
    let p = page("V=ℝ^(n)");
    let all = "@forall(a∈{Lambda}^(p)V)@forall(b∈{Lambda}^(q)V)@forall(c∈{Lambda}^(r)V)";
    p.holds(&format!("{all}a∧b∧c=(-1)^(pq+qr+pr)c∧b∧a"));
    p.holds(&format!("{all}a∧(b∧c)=(-1)^(p(q+r))(b∧c)∧a"));
    p.fails(&format!("{all}a∧b∧c=(-1)^(pq+qr)c∧b∧a"));
    // 奇数次の自乗は 0、偶数次は 0 とは限らない
    p.holds("@forall(a∈{Lambda}^(2k+1)V)a∧a=0");
    p.fails("@forall(a∈{Lambda}^(2k)V)a∧a=0");
    p.fails("@forall(a∈{Lambda}^(k)V)a∧a=0");
    // 展開: (a+b)∧(a+b)、次数が同じ奇数なら 0
    p.holds("@forall(a∈{Lambda}^(k)V)@forall(b∈{Lambda}^(k)V)(a+b)∧(a-b)=a∧a-b∧b-a∧b+b∧a");
    p.fails("@forall(a∈{Lambda}^(k)V)@forall(b∈{Lambda}^(k)V)(a+b)∧(a-b)=a∧a-b∧b");
}

#[test]
fn a_small_space_kills_high_degrees() {
    // 2 次元では p = q = 1 で破れる
    page("V=ℝ^(2)").fails("@forall(a∈{Lambda}^(p)V)@forall(b∈{Lambda}^(q)V)a∧b=b∧a");
    // 3 次元の 2k 次の自乗は、k = 0 の数のときだけ残る（1∧1 = 1）
    let k = page("V=ℝ^(3)").look("@forall(a∈{Lambda}^(2k)V)a∧a=0").kind;
    has(&k, "k = 0");
    // 決めていない名前は、数と思って掛けない
    page("V=ℝ^(n)").refused("@forall(a∈{Lambda}^(p)V)a∧g=(-1)^(p)g∧a", "g が決まっていません");
}

// ---- 2. 条件つきの ∃・いくつかの外積の和 ----

/// `u = (1, −1/2, 0)` の並びを読む
#[track_caller]
fn vectors(text: &str, names: &[&str]) -> Vec<Vec<f64>> {
    names
        .iter()
        .map(|n| {
            let head = format!("{n} = (");
            let at = text.find(&head).unwrap_or_else(|| panic!("「{text}」に {n} が無い")) + head.len();
            let end = at + text[at..].find(')').unwrap();
            text[at..end].replace('−', "-").split(", ").map(|x| x.split_once('/').map_or_else(|| x.parse::<f64>().unwrap(), |(a, b)| a.parse::<f64>().unwrap() / b.parse::<f64>().unwrap())).collect()
        })
        .collect()
}

fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

/// a∧b の (i,j) の係数の和が `want`（書いた組のほかは 0）か
#[track_caller]
fn rebuilds(pairs: &[(&Vec<f64>, &Vec<f64>)], want: &[(usize, usize, f64)]) {
    let n = pairs[0].0.len();
    for i in 0..n {
        for j in i + 1..n {
            let got: f64 = pairs.iter().map(|(a, b)| a[i] * b[j] - a[j] * b[i]).sum();
            let own = want.iter().find(|w| (w.0, w.1) == (i + 1, j + 1)).map_or(0.0, |w| w.2);
            assert!((got - own).abs() < 1e-12, "({}, {}) の係数が {got}（{own} のはず）", i + 1, j + 1);
        }
    }
}

#[test]
fn an_orthogonal_pair() {
    let p = page("{xi}=2e_1∧e_2+e_1∧e_3");
    for row in ["@exists(u)@exists(v){xi}=u∧v∧u*v=0", "@exists(u∈ℝ^(3))@exists(v∈ℝ^(3)){xi}=u∧v,u*v=0", "@exists(u∈ℝ^(3))@exists(v∈ℝ^(3))({xi}=u∧v)∧(u*v=0)", "@exists(u∈ℝ^(3))@exists(v∈ℝ^(3))u*v=0∧u∧v={xi}", "@exists(a∈ℝ^(3))@exists(b∈ℝ^(3)){xi}=a∧b∧a⟂b"] {
        p.holds(row);
        let names = if row.contains("(a∈") { ["a", "b"] } else { ["u", "v"] };
        let v = vectors(&p.look(row).kind, &names);
        assert_eq!(dot(&v[0], &v[1]), 0.0);
        rebuilds(&[(&v[0], &v[1])], &[(1, 2, 2.0), (1, 3, 1.0)]);
    }
    has(&p.all("@exists(u)@exists(v){xi}=u∧v∧u*v=0"), "3 次元のベクトル");
    // 平面に戻せない元は、条件があっても偽
    let p = page("V=ℝ^(4);;{xi}=e_1∧e_2+e_3∧e_4");
    p.fails("@exists(u∈V)@exists(v∈V){xi}=u∧v∧u*v=0");
    // 3 次元の 2 次の元は、どれも
    page("V=ℝ^(3)").holds("@forall({xi}∈{Lambda}^(2)V)@exists(u∈V)@exists(v∈V){xi}=u∧v∧u*v=0");
    page("V=ℝ^(4)").fails("@forall({xi}∈{Lambda}^(2)V)@exists(u∈V)@exists(v∈V){xi}=u∧v∧u*v=0");
    // 文字の係数は、条件で
    let k = page("V=ℝ^(4);;{xi}=e_1∧e_2+q*e_3∧e_4").look("@exists(u∈V)@exists(v∈V){xi}=u∧v∧u*v=0").kind;
    has(&k, "q = 0 のときだけ成り立つ");
}

#[test]
fn lengths_and_inner_products() {
    // |ξ|² = 4 + 1 = 5
    let p = page("{xi}=2e_1∧e_2+e_1∧e_3");
    let pair = "@exists(u∈ℝ^(3))@exists(v∈ℝ^(3)){xi}=u∧v";
    let found = |c: &str| {
        let row = format!("{pair},{c}");
        p.holds(&row);
        vectors(&p.look(&row).kind, &["u", "v"])
    };
    let v = found("u*v=3");
    assert!((dot(&v[0], &v[1]) - 3.0).abs() < 1e-12);
    rebuilds(&[(&v[0], &v[1])], &[(1, 2, 2.0), (1, 3, 1.0)]);
    let v = found("abs(u)=2");
    assert!((dot(&v[0], &v[0]) - 4.0).abs() < 1e-12);
    rebuilds(&[(&v[0], &v[1])], &[(1, 2, 2.0), (1, 3, 1.0)]);
    // |u|²|v|² = 1·4 < 5 は無理、1·9 は取れる（内積 ±2）
    p.fails(&format!("{pair},abs(u)=1,abs(v)=2"));
    let v = found("abs(u)=1,abs(v)=3");
    assert!((dot(&v[0], &v[0]) - 1.0).abs() < 1e-12 && (dot(&v[1], &v[1]) - 9.0).abs() < 1e-12);
    p.holds(&format!("{pair},abs(u)=1,abs(v)=3,u*v=2"));
    p.fails(&format!("{pair},abs(u)=1,abs(v)=3,u*v=1"));
    p.fails(&format!("{pair},abs(u)=1,abs(v)=3,u*v=0"));
    // |u| = |v|: ⁴√5 なので、組は書かずに理由だけ
    p.holds(&format!("{pair}∧abs(u)=abs(v)"));
    p.fails(&format!("{pair},abs(u)=abs(v),abs(u)=1"));
    p.fails(&format!("{pair},abs(u)=0"));
    // 向きの付いた正方形: |ξ| = 5
    let q = page("{xi}=3e_1∧e_2+4e_1∧e_3");
    q.fails(&format!("{pair},abs(u)=1,abs(v)=1"));
    q.holds(&format!("{pair},abs(u)=1,abs(v)=5,u*v=0"));
}

#[test]
fn conditions_with_a_given_vector() {
    // ξ の平面は (1,0,0) と (0,2,1) の張る平面
    let p = page("{xi}=2e_1∧e_2+e_1∧e_3;;w=(0,0,1)");
    let pair = "@exists(u∈ℝ^(3))@exists(v∈ℝ^(3)){xi}=u∧v";
    let row = format!("{pair},u*w=0");
    p.holds(&row);
    let v = vectors(&p.look(&row).kind, &["u", "v"]);
    assert_eq!(v[0][2], 0.0);
    rebuilds(&[(&v[0], &v[1])], &[(1, 2, 2.0), (1, 3, 1.0)]);
    p.holds(&format!("{pair},u*w=5"));
    // 2 本とも 3 つ目の成分が 0 なら、1 本の直線の上に乗ってつぶれる
    p.fails(&format!("{pair},u*w=0,v*w=0"));
    p.holds(&format!("{pair},u*w=0,u*v=0"));
    // 1 本を決めてしまう: 平面に乗っていれば取れ、乗っていなければ取れない
    p.holds(&format!("{pair},u=(1,2,1)"));
    p.fails(&format!("{pair},u=(1,1,1)"));
    // 成分の条件
    p.holds(&format!("{pair},u_3=0"));
}

#[test]
fn sums_of_two_planes() {
    let p = page("V=ℝ^(4);;{xi}=e_1∧e_2+3e_3∧e_4");
    let two = "@exists(u∈V)@exists(v∈V)@exists(w∈V)@exists(z∈V)";
    p.holds(&format!("{two}{{xi}}=u∧v+w∧z"));
    let all = p.all(&format!("{two}{{xi}}=u∧v+w∧z"));
    let v = vectors(&all, &["u", "v", "w", "z"]);
    rebuilds(&[(&v[0], &v[1]), (&v[2], &v[3])], &[(1, 2, 1.0), (3, 4, 3.0)]);
    has(&all, "最小の数は 2");
    // 引く形・倍の付いた形
    let k = p.look(&format!("{two}{{xi}}=u∧v-2w∧z")).kind;
    let v = vectors(&k, &["u", "v", "w", "z"]);
    let w: Vec<f64> = v[2].iter().map(|x| -2.0 * x).collect();
    rebuilds(&[(&v[0], &v[1]), (&w, &v[3])], &[(1, 2, 1.0), (3, 4, 3.0)]);
    // 1 個で足りる元も、2 個で書ける。要る数は 1
    let q = page("V=ℝ^(4);;{xi}=e_1∧e_2+e_1∧e_3");
    has(&q.all(&format!("{two}{{xi}}=u∧v+w∧z")), "最小の数は 1");
    // 4 次元の 2 次の元はどれも 2 個。6 次元では 3 個要るものがある
    p.holds(&format!("@forall({{eta}}∈{{Lambda}}^(2)V){two}{{eta}}=u∧v+w∧z"));
    page("V=ℝ^(6)").fails(&format!("@forall({{eta}}∈{{Lambda}}^(2)V){two}{{eta}}=u∧v+w∧z"));
    let six = page("V=ℝ^(6);;{xi}=e_1∧e_2+e_3∧e_4+e_5∧e_6");
    six.fails(&format!("{two}{{xi}}=u∧v+w∧z"));
    has(&six.look(&format!("{two}{{xi}}=u∧v+w∧z")).kind, "3 個");
    six.holds(&format!("{two}@exists(a∈V)@exists(b∈V){{xi}}=u∧v+w∧z+a∧b"));
    // 文字の係数は、条件で（6 次のパフィアン = q）
    let k = page("V=ℝ^(6);;{xi}=e_1∧e_2+e_3∧e_4+q*e_5∧e_6").look(&format!("{two}{{xi}}=u∧v+w∧z")).kind;
    has(&k, "q = 0 のときだけ成り立つ");
    // 2 次でない元
    page("V=ℝ^(4);;{xi}=e_1∧e_2∧e_3").fails(&format!("{two}{{xi}}=u∧v+w∧z"));
    // 直交も付けられる
    p.holds(&format!("{two}{{xi}}=u∧v+w∧z∧u*v=0"));
    six.fails(&format!("{two}{{xi}}=u∧v+w∧z,u*v=0"));
}

#[test]
fn sums_over_a_finite_field() {
    // 𝔽₂ でも、階数で決まる（ξ∧ξ = 2(…) = 0 では決めない）
    let p = page("V={vec_F}_2^(4);;{xi}=e_1∧e_2+e_3∧e_4");
    p.fails("@exists(u∈V)@exists(v∈V){xi}=u∧v");
    p.holds("@exists(u∈V)@exists(v∈V)@exists(w∈V)@exists(z∈V){xi}=u∧v+w∧z");
    p.refused("@exists(u∈V)@exists(v∈V){xi}=u∧v,u*v=0", "ℝ");
}

#[test]
fn linear_equations_with_a_condition() {
    // e₁∧u = e₁∧e₂ の解は u = e₂ + t e₁。e₁ に直交させると 1 つ
    let p = page("V=ℝ^(3)");
    p.holds("@exists(u∈V)e_1∧u=e_1∧e_2,u*(1,0,0)=0");
    let v = vectors(&p.look("@exists(u∈V)e_1∧u=e_1∧e_2,u*(1,0,0)=4").kind, &["u"]);
    assert_eq!(v[0], [4.0, 1.0, 0.0]);
    p.fails("@exists(u∈V)e_1∧u=e_1∧e_2,u*(0,1,0)=0");
}

#[test]
fn a_wedge_of_statements_is_still_logic() {
    // 命題・条件の ∧ は、今までの読み
    let p = page("");
    assert!(p.look("@exists(x∈ℝ)x>0∧x^(2)=2").kind.contains('真'));
    has(&p.look("x>0∧y>0").kind, "領域");
}

// ---- 3. 番号の組を動かす和 ----

#[test]
fn cauchy_binet_over_sets() {
    // A の小行列式: −3, −6, −3、B（縦 3 行）の小行列式: 1, 3, 6。和は −3−18−18 = −39
    let p = page("A=⟦1,2,3;4,5,6⟧;;B=⟦1,0;2,1;0,3⟧");
    for sum in [
        "@sumset(S;⊤)@det {A_S}@det {B_S}",
        "@sumset(S;⊤)@det({A_S})@det({B_S})",
        "@sumset(J;J⊂⦃1,2,3⦄,abs(J)=2)@det {A_J}@det {B_J}",
        "@sumset(S;S∈nCr(@gauss(3),2))@det {A_S}@det {B_S}",
        "@sumset(i;1<=i<j<=3)@det A_(ij)@det B_(ij)",
        "@sumset(p;1<=p<q<=n)@det A_(pq)@det B_(pq)",
        "@sumset(i;1<=i<j<=3)@det A_(⦃i,j⦄)@det B_(⦃i,j⦄)",
        "@sumset(i;1<=i<j<=3)(a_(1i)a_(2j)-a_(1j)a_(2i))(b_(i1)b_(j2)-b_(j1)b_(i2))",
    ] {
        let row = format!("@det(AB)={sum}");
        p.holds(&row);
        if sum.contains("@det") {
            has(&p.look(&row).kind, "左辺は −39、右辺は −39");
        }
        p.fails(&format!("@det(AB)=-{sum}"));
        p.fails(&format!("@det(BA)={sum}"));
    }
    assert_eq!(p.exact("@sumset(S;⊤)@det {A_S}@det {B_S}"), "-39");
    // 1 つずつの積でなく、2 乗の和（グラム行列式）: 9 + 36 + 9 = 54
    p.holds("@det(AA^(T))=@sumset(S;⊤)(@det {A_S})^(2)");
    p.fails("@det(AA^(T))=@sumset(S;⊤)@det {A_S}");
    // 大きさの合わない組は、理由を言う
    p.refused("@det(AB)=@sumset(S;S⊂⦃1,2,3⦄,abs(S)=1)@det {A_S}@det {B_S}", "2 個選んで");
    p.refused("@sumset(S;⊤)@det {C_S}@det {B_S}", "C が決まっていません");
}

#[test]
fn three_columns_and_letters() {
    // 3×4 と 4×3。A の列 {1,2,3} だけが 0 でない小行列式を持つ形: det(AB) = 2·(B の上の 3 行の行列式 = 1) = 2
    let p = page("A=⟦1,0,0,0;0,1,0,0;0,0,2,0⟧;;B=⟦1,0,0;0,1,0;0,0,1;5,6,7⟧");
    p.holds("@det(AB)=@sumset(i;1<=i<j<k<=4)@det A_(ijk)@det B_(ijk)");
    p.holds("@det(AB)=@sumset(S;⊤)@det {A_S}@det {B_S}");
    assert_eq!(p.exact("@sumset(i;1<=i<j<k<=4)@det A_(ijk)@det B_(ijk)"), "2");
    p.fails("@det(AB)=2@sumset(i;1<=i<j<k<=4)@det A_(ijk)");
    // 文字の成分でも、どの値でも
    let p = page("A=⟦a,b,c;d,f,g⟧;;B=⟦p,q;r,s;t,u⟧");
    p.holds("@det(AB)=@sumset(S;⊤)@det {A_S}@det {B_S}");
    assert!(!p.look("@det(AB)=@sumset(S;⊤)@det {A_S}+@sumset(S;⊤)@det {B_S}").kind.starts_with("成り立つ（真）"));
}

#[test]
fn sums_of_principal_minors_by_sets() {
    // 正方行列の A_S は主小行列: [[2,1,0],[0,3,1],[1,0,1]] の 2 次は 6 + 2 + 3 = 11
    let p = page("A=⟦2,1,0;0,3,1;1,0,1⟧");
    p.holds("@tr{Lambda}^(2)A=@sumset(S;S⊂⦃1,2,3⦄,abs(S)=2)@det {A_S}");
    p.fails("@tr{Lambda}^(2)A=@sumset(S;S⊂⦃1,2,3⦄,abs(S)=1)@det {A_S}");
    assert_eq!(p.exact("@sumset(S;S⊂⦃1,2,3⦄,abs(S)=2)@det {A_S}"), "11");
    // 組の全部（空も）の和は det(I+A) = 1 + 6 + 11 + 7 = 25
    assert_eq!(p.exact("@sumset(S;S⊂⦃1,2,3⦄)@det {A_S}"), "25");
    p.refused("@sumset(S;⊤)@det {A_S}", "大きさが決まりません");
}

#[test]
fn ordinary_sums_are_not_taken() {
    // 組を動かさない和・正方行列の成分は、今までの読み
    let p = page("A=⟦1,2;3,4⟧");
    assert_eq!(p.exact("@det A"), "-2");
    let q = page("").exact("@sumset(k;1<=k<=4)k^(2)");
    assert_eq!(q, "30");
    // 行 i と列 1 を除いた行列 A_{\hat i\hat 1} の余因子展開（i は組ではない）。値は 13
    let p = page("A=⟦2,1,0;0,3,1;1,0,2⟧");
    p.holds("@sumset(i;⊤)(-1)^(i+1)A_(i,1)@det(A_({hat_i} , {hat_1}))=@det(A)");
    p.fails("@sumset(i;⊤)(-1)^(i+1)A_(i,1)@det(A_({hat_i} , {hat_1}))=2@det(A)");
}

// ---- 4. 文字の行列の逆行列・固有値 ----

#[test]
fn inverses_with_letters() {
    let p = page("A=⟦a,b;c,d⟧");
    assert_eq!(p.exact("A^(-1)"), "\\frac{1}{ad-bc}\\begin{pmatrix}d&-b\\\\-c&a\\end{pmatrix}");
    let all = p.all("A^(-1)");
    has(&all, "ad − bc ≠ 0 のとき");
    has(&all, "ad − bc = 0 のときは、逆行列がありません");
    assert_eq!(p.exact("@inv A"), p.exact("A^(-1)"));
    // 名前を変えても・定数の成分でも（det = 3p − 2）
    let q = page("M=⟦p,2;1,3⟧");
    assert_eq!(q.exact("M^(-1)"), "\\frac{1}{3p-2}\\begin{pmatrix}3&-2\\\\-1&p\\end{pmatrix}");
    // 行列式が数なら、割る式は無い
    let u = page("U=⟦1,s;0,1⟧");
    assert_eq!(u.exact("U^(-1)"), "\\begin{pmatrix}1&-s\\\\0&1\\end{pmatrix}");
    assert!(!u.all("U^(-1)").contains('≠'));
    page("A=⟦a,b;2a,2b⟧").refused("{Lambda}^(1)(A^(-1))", "いつも 0");
}

#[test]
fn inverses_in_the_middle_degree() {
    let p = page("A=⟦a,b,0;c,d,0;0,0,1⟧");
    // Λ²(A⁻¹) = (Λ²A)⁻¹。Λ²A = diag(ad−bc) ⊕ [[a,b],[c,d]]
    p.holds("{Lambda}^(2)(A^(-1))=({Lambda}^(2)A)^(-1)");
    // 文字は決まった数なので、合わない式は、成り立つ条件を言う
    for wrong in ["{Lambda}^(2)(A^(-1))={Lambda}^(2)A", "{Lambda}^(2)(A^(-1))=2({Lambda}^(2)A)^(-1)"] {
        assert!(!p.look(wrong).kind.starts_with("成り立つ（真）"), "{wrong}");
    }
    has(&p.all("{Lambda}^(2)(A^(-1))=({Lambda}^(2)A)^(-1)"), "ad − bc ≠ 0");
    assert_eq!(p.exact("({Lambda}^(2)A)^(-1)"), "\\frac{1}{ad-bc}\\begin{pmatrix}1&0&0\\\\0&d&-b\\\\0&-c&a\\end{pmatrix}");
    // 2 次の最高次: 1/det
    let q = page("A=⟦a,b;c,d⟧");
    q.holds("@det{Lambda}^(1)(A^(-1))=1/@det A");
    assert!(!q.look("@det{Lambda}^(1)(A^(-1))=@det A").kind.starts_with("成り立つ（真）"));
    // 決めてある数・スライダーの行列は、今までの答え
    let r = page("A=⟦a,2;1,3⟧").with("a", 1.0);
    r.look("({Lambda}^(2)A)^(-1)");
}

#[test]
fn eigenvalues_with_letters() {
    // 三角行列は対角の成分
    let p = page("A=⟦a,b;0,d⟧");
    assert_eq!(p.exact("@eig(A)"), "\\lambda=a,\\d");
    // 重なる固有値
    has(&page("A=⟦a,1;0,a⟧").look("@eig(A)").kind, "a（2 重）");
    // 一般の 2 次
    let q = page("A=⟦a,b;c,d⟧");
    assert_eq!(q.exact("@eig(A)"), "\\lambda=\\frac{a+d\\pm\\sqrt{a^{2}+d^{2}-2ad+4bc}}{2}");
    has(&q.all("@eig(A)"), "λ² − (a + d)λ + ad − bc");
    // 対称: [[p,q],[q,p]] は p ± q（平方根が外れる）
    let s = page("A=⟦p,q;q,p⟧").look("@eig(A)").kind;
    assert!(s.contains("p + q") && s.contains("p − q"), "{s}");
    // Λ²A の固有値は、2 つずつの積
    let t = page("A=⟦a,1,0;0,b,1;0,0,c⟧").look("@eig({Lambda}^(2)A)").kind;
    assert!(["ab", "ac", "bc"].iter().all(|w| t.contains(w)), "{t}");
    // 3 次のまま残るものは、方程式を答える
    let u = page("A=⟦0,0,c;1,0,b;0,1,a⟧").look("@eig(A)");
    has(&u.kind, "λ³ − aλ² − bλ − c = 0");
    has(&u.kind, "3 つの根");
}

// ---- 6. 双対の基底 e^i を、決まりの行より先に使う一覧 ----

/// 行の順を入れ替えた全部の一覧
fn orders(rows: &[&str]) -> Vec<Vec<String>> {
    if rows.is_empty() {
        return vec![Vec::new()];
    }
    (0..rows.len())
        .flat_map(|k| {
            let rest: Vec<&str> = rows.iter().enumerate().filter(|x| x.0 != k).map(|x| *x.1).collect();
            orders(&rest).into_iter().map(move |mut v| {
                v.insert(0, rows[k].to_string());
                v
            })
        })
        .collect()
}

#[test]
fn a_covector_does_not_depend_on_the_order_of_rows() {
    // 教科書の 5 通りの書き方。どれも α(e₁) = 2、α(e₃) = −1
    for rows in [
        vec!["e^(i)(e_(j))=@cdiff(ij)", "{alpha}=2e^(1)-e^(3)"],
        vec!["{vec_e}^(i)({vec_e}_(j))=@cdiff(ij)", "{alpha}=2e^(1)-e^(3)", "V=ℝ^(3)"],
        vec!["@dot(e^(i),e_(j))=@cdiff(ij)", "{alpha}=2e^(1)-e^(3)"],
        vec!["V=ℝ^(3)", "{alpha}=2e^(1)-e^(3)", "{alpha}∈V^(∗)"],
        vec!["{alpha}=2e^(1)-e^(3)"],
    ] {
        for order in orders(&rows) {
            let p = page(&order.join(";;"));
            assert_eq!(p.exact("{alpha}(e_1)"), "2", "{order:?}");
            assert_eq!(p.exact("{alpha}(e_3)"), "-1", "{order:?}");
            p.holds("{alpha}(e_2)=0");
            p.fails("{alpha}(e_1)=3");
            // α の行は、値のスライダーでなく、双対の元
            if rows.len() > 1 {
                has(&p.look("{alpha}=2e^(1)-e^(3)").kind, "双対");
            }
        }
    }
    // 所属を 1 行で書いたもの・基底の並び
    let p = page("V=ℝ^(3);;{omega}=2e^(1)-e^(3)∈V^(∗)");
    has(&p.look("{omega}=2e^(1)-e^(3)∈V^(∗)").kind, "双対");
    assert_eq!(p.exact("{omega}(e_1)"), "2");
    p.holds("⦃e^(1),e^(2),e^(3)⦄⊂V^(∗)");
    p.fails("⦃e^(1),e^(2)∧e^(3)⦄⊂V^(∗)");
    // α∧β と使う一覧
    for order in orders(&["{alpha}=2e^(1)-e^(3)", "{beta}=e^(2)", "u=(1,2,3)", "v=(0,1,1)"]) {
        let p = page(&order.join(";;"));
        // α(u) = −1, α(v) = −1, β(u) = 2, β(v) = 1 → −1·1 + 1·2 = 1
        assert_eq!(p.exact("({alpha}∧{beta})(u,v)"), "1", "{order:?}");
    }
}

#[test]
fn powers_of_e_stay_numbers() {
    // 双対の基底を使う印の無い一覧では、自然対数の底
    let k = page("").look("a=2e^(1)-e^(3)").kind;
    assert!(!k.contains("双対"), "{k}");
    let q = page("e_1∧e_2=0").look("b=e^(2)");
    assert!(!q.kind.contains("双対"), "{}", q.kind);
    // 使い方から分かる一覧でも、ほかの行の e^2 は数のまま
    let r = page("{alpha}=2e^(1)-e^(3);;{alpha}(e_1)").look("y=e^(2)x");
    assert!(!r.kind.contains("双対"), "{}", r.kind);
}
