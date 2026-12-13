use graph_core::plot;

#[test]
fn rotating_five_cube_preserves_all_sheets_and_detects_clipping() {
    let domain = [-3.5, 3.5, -3.5, 3.5, -3.5, 3.5];
    let axes = [0, 1, 2];
    let mut angles = [0.0; 10];
    angles[4] = 20f64.to_radians();
    angles[6] = 35f64.to_radians();
    let mut m = plot("(t_1,t_2,t_3,t_4,t_5)", &domain, 60, 40, "t1,t2,t3,t4,t5", &[-1., 1.].repeat(5),
        "", &[], "", 5, &axes, &[0.; 5], &[f64::NAN; 10], "", &[], 16, &angles, &[0.; 5], 5.25, 0, false, false, 3, false, 1).unwrap();
    let shape = m.take_shape().unwrap();
    let expected = m.take_indices();
    for angle in [20f64, 55., 90., 150.] {
        angles[2] = angle.to_radians();
        let mut rotated = shape.project(&domain, 5, &axes, &angles, &[0.; 5], 5.25).unwrap();
        let side = shape.regular_grid_side(&rotated);
        assert!(side > 1);
        assert_eq!(rotated.take_positions().len(), 640 * side * side * 3);
        assert_eq!(rotated.take_indices(), expected);
        assert!(rotated.take_outline().is_empty());
    }
    let clipped = shape.project(&domain, 5, &axes, &angles, &[0.; 5], 0.5).unwrap();
    assert_eq!(shape.regular_grid_side(&clipped), 0);
    assert!(clipped.indices().len() < expected.len());
}
