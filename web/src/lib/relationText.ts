// 関係の判定の文（文書 13 の FN0。計算エンジンの relation::judge::Report::flatten の 88 個の並びから作る）。
// 並び: [台, lo, hi, 調べた点の数, 組の数, (格, 理由, 証拠 6 個) × 10, 右の lo, 右の hi, 予定の点の数]。
// 台は 0 実数・1 平面・2 有限。格は 0 判定できない・1 証明つき（✓）・2 反例あり（✗）・3 反例なし・4 見つからない（2.3・D4）。
// 情報の行に出す道（⚙・反例の印）は RL7 で作る。ここは文だけ

/** 性質の名前（Report::verdicts の添字の順） */
export const PROPERTY_NAMES = ['各 x に y がある', 'y は 1 つまで', '単射', '全射', '反射律', '非反射律', '対称律', '反対称律', '推移律', '完全律'] as const

/** 証拠の点の数（性質ごと。2.7 の並び） */
const WITNESS_POINTS = [1, 3, 3, 1, 1, 1, 2, 2, 3, 2]

/** ✓ の理由（1 全数・2 代入・3 核の形・4 引き戻した順序・5 値 = 式・6 階数） */
const REASONS = ['', '全数', '代入', '核の形', '引き戻した順序', '値 = 式', '階数']

function num(v: number): string {
  const t = Number.isInteger(v) ? String(v) : String(+v.toPrecision(6))
  return t.replace(/^-/, '−')
}

/** 性質 k の格 */
function grade(flat: number[], k: number): number {
  return flat[5 + 8 * k]
}

/** 性質 k の文（格が 0 なら null） */
function verdictText(flat: number[], k: number, dims: number): string | null {
  const base = 5 + 8 * k
  const g = flat[base]
  const name = PROPERTY_NAMES[k]
  if (g === 1) {
    const reason = REASONS[flat[base + 1]] ?? ''
    return reason ? `${name} ✓（${reason}）` : `${name} ✓`
  }
  if (g === 2 || g === 4) {
    const w = flat.slice(base + 2, base + 2 + Math.min(6, WITNESS_POINTS[k] * dims)).map(num)
    const pts: string[] = []
    for (let i = 0; i < w.length; i += dims) pts.push(dims === 1 ? w[i] : `(${w.slice(i, i + dims).join(', ')})`)
    const at = pts.length === 1 && dims === 1 ? `x = ${pts[0]}` : dims === 1 ? `(${pts.join(', ')})` : pts.join(', ')
    return g === 2 ? `${name} ✗ ${at}` : `${name}: 相手が見つからない ${at}`
  }
  if (g === 3) return `${name} 反例なし`
  return null
}

/**
 * まとめ（D4）: 反射・対称・推移が全部 ✓ なら「→ 同値関係」、反射・反対称・推移が全部 ✓ なら「→ 半順序」（完全も ✓ なら「→ 全順序」）。
 * ✗ が無く、✓ でないもの（反例なし）があれば「…の反例は見つからなかった（証明ではない）」。✗ があれば書かない
 */
function summary(flat: number[]): string | null {
  const kinds: [string, number[]][] = [
    ['同値関係', [4, 6, 8]],
    ['半順序', [4, 7, 8]],
  ]
  for (const [name, ks] of kinds) {
    const gs = ks.map((k) => grade(flat, k))
    if (gs.every((g) => g === 1)) return name === '半順序' && grade(flat, 9) === 1 ? '→ 全順序' : `→ ${name}`
  }
  for (const [name, ks] of kinds) {
    const gs = ks.map((k) => grade(flat, k))
    if (gs.every((g) => g === 1 || g === 3) && gs.includes(3)) return `${name}の反例は見つからなかった（証明ではない）`
  }
  return null
}

/** 判定の文（並びの長さが違えば null）。例: 「全部の組（144 組）を調べた · 反射律 ✓（全数） · … · 完全律 ✗ (2, 3) · → 半順序」 */
export function relationText(flat: number[]): string | null {
  if (flat.length !== 88) return null
  const [carrier, lo, hi, samples, pairs] = flat
  const planned = flat[87]
  const head =
    carrier === 2
      ? `全部の組（${pairs} 組）を調べた`
      : `[${num(lo)}, ${num(hi)}] の ${samples} 点で調べた${samples < planned ? '（時間で途中まで）' : ''}`
  const dims = carrier === 1 ? 2 : 1
  const parts = [head]
  for (let k = 0; k < 10; k++) {
    const t = verdictText(flat, k, dims)
    if (t) parts.push(t)
  }
  const s = summary(flat)
  if (s) parts.push(s)
  return parts.join(' · ')
}
