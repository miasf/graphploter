//! 曲線・曲面の名前を略した κ(0)・τ(t)・K(1,0): 一覧の曲線・曲面が 1 つだけのとき

#[path = "common/view.rs"]
mod view;
use view::Sheet;

const HELIX: &str = "c(t)=(cos (t), sin (t),t)";
const SADDLE: &str = "S(u,v)=(u,v,u^(2)-v^(2))";

fn truth(rows: &[&str]) -> Option<bool> {
    let k = Sheet::new(rows).read(rows.len() - 1).map(|l| l.kind).unwrap_or_default();
    [("（真）", true), ("（偽）", false)].iter().find(|p| k.contains(p.0)).map(|p| p.1)
}

#[test]
fn the_only_curve_or_surface() {
    for (rows, want) in [
        ([HELIX, "{kappa} (0)=((1)/(2))"], true),
        ([HELIX, "{kappa} (0)=1"], false),
        ([HELIX, "@forall(t) tau (t)=((1)/(2))"], true),
        ([HELIX, "@forall(t) tau (t)=1"], false),
        ([SADDLE, "K(0,0)=-4"], true),
        ([SADDLE, "K(0,0)=4"], false),
        ([SADDLE, "H(0,0)=0"], true),
    ] {
        assert_eq!(truth(&rows), Some(want), "{rows:?}");
    }
}

#[test]
fn own_names_and_two_curves_are_left_alone() {
    // 自分で決めた κ
    assert_eq!(truth(&[HELIX, "{kappa} (t)=3t", "{kappa} (2)=6"]), Some(true));
    // 曲線が 2 本なら、どちらの曲率か決まらない
    let two = Sheet::new(&[HELIX, "b(t)=(t,t^(2))", "{kappa} (0)=((1)/(2))"]).read(2).map(|l| l.kind).unwrap_or_default();
    assert!(!two.contains("曲率"), "{two}");
}

#[test]
fn short_names_of_the_poisson_law() {
    for law in ["X∼{Poi}(3)", "X∼{Pois}(3)"] {
        assert_eq!(truth(&[law, "@prob(@cases(1,X=0;0)) =e^(-3)"]), Some(true));
        assert_eq!(truth(&[law, "@prob(@cases(1,X=0;0)) =3e^(-3)"]), Some(false));
    }
}
