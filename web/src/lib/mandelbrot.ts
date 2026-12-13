// 比較用。保存データや共有リンクの設定には加えない。
export const interiorEnabled = typeof location === 'undefined' || !new URLSearchParams(location.search).has('noInterior')

export const MANDELBROT_INTERIOR = /* glsl */ `
#if defined(F_MANDELBROT) && !defined(F_JULIA) && !defined(F_NEWTON) && !defined(F_PAINT) && !defined(F_NO_INTERIOR)
#define F_TEST_INTERIOR
bool fInterior(vec2 c, vec2 start, float radius) {
  if (!(radius >= 2.0) || any(notEqual(start, vec2(0.0)))) return false;
  // 既に丸めた画素座標について判定。範囲を絞り、境界の両側に丸め幅を残す。
  if (abs(c.x) > 1.25 || abs(c.y) > 0.75) return false;
  float y2 = c.y * c.y;
  float b = c.x + 1.0;
  float a = c.x - 0.25;
  float q = a * a + y2;
  // highp (binary32): |a| <= 1.5, q <= 2.813。差・積・和を各 2^-23 で
  // 外向きに見積もると q の誤差 < 1.4e-6、最後の積と右辺を合わせて < 1.5e-5。
  const float margin = 0.00002;
  return b * b + y2 < 0.0625 - margin || q * (q + a) < 0.25 * y2 - margin;
}
#endif
`
