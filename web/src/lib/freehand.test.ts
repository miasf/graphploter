// 手で描いた曲線を点のリストにする（文書 4 の E2）。`npm test` で実行する
import { digitsFor, freeListName, pointsToLatex, replaceEpicycleCurve, simplify, type Pt } from './freehand.ts'
import { latexToText } from './latex.ts'

let failures = 0
function check(name: string, ok: boolean, detail = '') {
  if (ok) {
    console.log(`OK  ${name}`)
  } else {
    failures++
    console.log(`NG  ${name}${detail ? `\n    ${detail}` : ''}`)
  }
}

/** 点と折れ線の距離 */
function distanceToPolyline(p: Pt, line: Pt[]): number {
  let best = Infinity
  for (let k = 0; k + 1 < line.length; k++) {
    const [a, b] = [line[k], line[k + 1]]
    const dx = b[0] - a[0]
    const dy = b[1] - a[1]
    const len2 = dx * dx + dy * dy
    const u = len2 > 0 ? Math.min(1, Math.max(0, ((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / len2)) : 0
    best = Math.min(best, Math.hypot(p[0] - (a[0] + u * dx), p[1] - (a[1] + u * dy)))
  }
  return best
}

// 円をなぞった 2,000 点（手ぶれのような小さな揺れ付き）
const circle: Pt[] = []
for (let k = 0; k < 2000; k++) {
  const t = (2 * Math.PI * k) / 1999
  const r = 2 + 0.001 * Math.sin(37 * t)
  circle.push([r * Math.cos(t), r * Math.sin(t)])
}
const span = 8 // 表示範囲の幅
const tol = 2e-3 * span
const thin = simplify(circle, tol, 256)
check('円の 2,000 点が 256 点以下になる', thin.length <= 256 && thin.length >= 8, `${thin.length} 点`)
const worst = Math.max(...circle.map((p) => distanceToPolyline(p, thin)))
check('間引いた線からのずれが許した幅以内', worst <= tol + 1e-12, `${worst} > ${tol}`)
check('両端は残る', thin[0] === circle[0] && thin[thin.length - 1] === circle[circle.length - 1])

// 上限が小さいと、幅を広げて上限に収める
const few = simplify(circle, 1e-9, 20)
check('上限 20 点に収める', few.length <= 20 && few.length >= 3, `${few.length} 点`)

// 直線の上の点は両端だけ
check('直線は両端だけ', simplify([[0, 0], [1, 1], [2, 2], [3, 3]], 1e-6, 256).length === 2)
// 同じ点の続きと NaN は捨てる
check('同じ点・NaN を捨てる', simplify([[0, 0], [0, 0], [NaN, 1], [1, 0]], 0.1, 256).length === 2)

// LaTeX と計算エンジンの文字列
const digits = digitsFor(span)
check('幅 8 の 10⁻³ の桁は小数 3 桁', digits === 3, `${digits}`)
check('幅 0.05 は小数 5 桁', digitsFor(0.05) === 5, `${digitsFor(0.05)}`)
const tex = pointsToLatex([[1.23456, -0.5], [-0.0001, 2]], 3)
check('pointsToLatex', tex === '\\left[\\left(1.235,-0.5\\right),\\left(0,2\\right)\\right]', tex)
const text = latexToText(`P_1=${pointsToLatex(thin, digits)}`)
const nums = text.match(/-?\d+(?:\.\d+)?/g)?.map(Number) ?? []
// 最初の 1 は名前 P_1 の添字
const back: Pt[] = []
for (let k = 1; k + 1 < nums.length; k += 2) back.push([nums[k], nums[k + 1]])
const same = back.length === thin.length && back.every((p, k) => Math.abs(p[0] - thin[k][0]) <= 5e-4 + 1e-12 && Math.abs(p[1] - thin[k][1]) <= 5e-4 + 1e-12)
check('計算エンジンの文字列に戻すと同じ点（丸めの範囲で）', same, text.slice(0, 120))

check('空いている名前', freeListName(['P_1', 'P_2', 'a']) === 'P_3' && freeListName([]) === 'P_1')

// 周転円の行の γ を置き換える
const r1 = replaceEpicycleCurve('\\operatorname{epicycles}\\left(e^{it}+\\frac{1}{2}e^{-3it},N,\\tau\\right)', 'P_2')
check('γ（式）を名前に', r1 === '\\operatorname{epicycles}\\left(P_2,N,\\tau\\right)', String(r1))
const r2 = replaceEpicycleCurve('\\operatorname{epicycles}\\left(\\left[\\left(1,1\\right),\\left(-1,1\\right)\\right],50,2\\right)', 'P_1')
check('γ（点のリスト）を名前に', r2 === '\\operatorname{epicycles}\\left(P_1,50,2\\right)', String(r2))
const r3 = replaceEpicycleCurve('\\operatorname{epicycles}\\left(\\left(\\cos t,\\sin 2t\\right),20,s\\right)', 'P_1')
check('γ（組）を名前に', r3 === '\\operatorname{epicycles}\\left(P_1,20,s\\right)', String(r3))
check('周転円の行でなければ null', replaceEpicycleCurve('y=x^2', 'P_1') === null)

if (failures > 0) throw new Error(`${failures} 件失敗`)
