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
