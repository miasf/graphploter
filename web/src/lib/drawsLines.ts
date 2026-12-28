// 行の種類の文から、線だけを描いている行かを決める（⚙ に「線の太さ」を出し、効かない「面の濃さ」を出さない）。
// 媒介変数の曲線・点は、媒介変数の数で決まる（ExpressionItem.svelte の isCurve）

/** 2D の y = f(x)・等式・切り口、連立方程式の曲線、値が複素数の等式（Re F = Im F = 0）の行か */
export function drawsLines(kind: string | undefined): boolean {
  if (!kind) return false
  return /^[^\s=]+ = f\([^,()]*\)(?!の| の値)/.test(kind) || /^(陰関数の曲線|連立方程式の曲線)/.test(kind) || /^[^\s=]+ = f\([^()]*\) の切り口/.test(kind) || /^複素数の陰関数（Re F = Im F = 0/.test(kind)
}
