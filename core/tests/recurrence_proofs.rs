//! 端が番号の和の等式（二項定理・ヴァンデルモンド・上の番号の和）を漸化式で、べきと階乗の不等式を帰納法で決める。真と偽を対で

#[path = "common/view.rs"]
mod view;
use view::Sheet;

fn check(rows: &[(&str, bool)]) {
    for (row, truth) in rows {
        let kind = Sheet::new(&[row]).set("line", true).read(0).map(|l| l.kind).unwrap_or_else(|e| e);
        let want = if *truth { "成り立つ（真）" } else { "成り立たない（偽）" };
        assert!(kind.starts_with(want), "{row}\n → {kind}");
    }
}

#[test]
fn hockey_stick() {
    check(&[("@sum(j,r,n) nCr(j,r) = nCr(n+1,r+1)", true)]);
}

#[test]
fn binomial_sums_by_recurrence() {
    check(&[
        ("@sum(k,0,n) nCr(n,k) x^k = (1+x)^n", true),
        ("@sum(k,0,n) nCr(n,k) x^k = (1+x)^(n+1)", false),
        ("(a+b)^n = @sum(k,0,n) nCr(n,k) a^(n-k) b^k", true),
        ("(a-b)^n = @sum(k,0,n) nCr(n,k) a^(n-k) b^k", false),
                ("@sum(j,r,n) nCr(j,r) = nCr(n+1,r)", false),
        ("@sum(k,0,r) nCr(m,k) nCr(n,r-k) = nCr(m+n,r)", true),
        ("@sum(k,0,r) nCr(m,k) nCr(n,r-k) = nCr(m+n,r)+k-k+1", false),
        ("@sum(k,0,n) 1/(k+1) nCr(n,k) = (2^(n+1)-1)/(n+1)", true),
        ("@sum(k,0,n) 1/(k+1) nCr(n,k) = 2^(n+1)/(n+1)", false),
        ("@sum(k,0,n) (-1)^k nCr(n,k)/(k+1) = 1/(n+1)", true),
        ("@sum(k,1,n) k k! = (n+1)!-1", true),
        ("@sum(k,1,n) k k! = (n+1)!-n", false),
    ]);
}

#[test]
fn for_all_numbers() {
    check(&[
        ("@forall(n∈ℕ) @sum(k,0,n) nCr(n,k) = 2^n", true),
        ("@forall(n∈ℕ) @sum(k,0,n) nCr(n,k) = 2^n+1", false),
        ("@forall(n∈ℕ) @sum(k,0,n) nCr(n,k)^2 = nCr(2n,n)", true),
        ("@forall(n∈ℕ) @forall(x∈ℝ) @sum(k,0,n) nCr(n,k) x^k = (1+x)^n", true),
        ("@forall(m∈ℕ) @forall(n∈ℕ) @forall(r∈ℕ) @sum(k,0,r) nCr(m,k) nCr(n,r-k) = nCr(m+n,r)", true),
        ("@forall(n∈ℕ) @forall(r∈ℕ) r≤n ⇒ @sum(j,r,n) nCr(j,r) = nCr(n+1,r+1)", true),
        // n が負の整数なら、和は空で 0
        ("@forall(n∈ℤ) @sum(k,0,n) nCr(n,k) = 2^n", false),
    ]);
}

#[test]
fn powers_by_induction() {
    check(&[
        ("@forall(n∈ℕ) n≥5 ⇒ n^2<2^n", true),
        ("@forall(n∈ℕ) n≥4 ⇒ n^2<2^n", false),
        ("@forall(n∈ℕ) n≥4 ⇒ 2^n<n!", true),
        ("@forall(n∈ℕ) n≥3 ⇒ 2^n<n!", false),
        ("@forall(n∈ℕ) n≥10 ⇒ n^3<2^n", true),
        ("@forall(n∈ℕ) n≥9 ⇒ n^3<2^n", false),
        ("@forall(n∈ℕ) 3^n≥2n+1", true),
        ("@forall(n∈ℕ) 3^n>2n+1", false),
        ("@forall(n∈ℕ) (1/2)^n≤1/(n+1)", true),
        ("@forall(n∈ℕ) (1/2)^n<1/(n+1)", false),
    ]);
}
