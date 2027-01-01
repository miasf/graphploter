// 多項式の項と根を見るボタン: 項を矢印でつなぐ（core/src/views/term_arrows.rs）・重根をもつ所（root_shadow.rs）・最大の項の線（amoebas.rs）。
// どの行に出すかは、式の形だけで決める（計算の結果で出入りすると、下の欄が動く。docs/ui-layout.md）。画面を使わない計算だけ（テストする）
import type { PlotItem } from '../types'
import type { ViewValue } from './panels'

type Row = Pick<PlotItem, 'latex' | 'param'> & { view?: PlotItem['view']; integralOf?: number; regionName?: string }

export type PolynomialPicture = 'term_arrows' | 'root_shadow' | 'amoebas'

/** 字の大きさ・空白を除いた文（`\alpha z` のように命令の後ろに字が続く所は、名前がつながらないように括弧で包む） */
const tidy = (latex: string) => latex.replace(/(\\[a-zA-Z]+)\s+(?=[a-zA-Z])/g, '{$1}').replace(/\\(?:left|right|displaystyle|limits|,|;|!|:)(?![a-zA-Z])|\\ |\s+/g, '').replace(/\\[lr]vert(?![a-zA-Z])/g, '|')

/** 関数・記号の無い、足し算・掛け算・累乗・分数だけの文か */
const plain = (text: string) => !/\\(?!cdot(?![a-zA-Z])|frac(?![a-zA-Z])|dfrac(?![a-zA-Z])|tfrac(?![a-zA-Z])|times(?![a-zA-Z])|(?:alpha|beta|gamma|delta|varepsilon|epsilon|lambda|mu|nu|rho|sigma|tau|theta|phi|varphi|omega|zeta|pi|xi|eta|kappa)(?![a-zA-Z]))|[=<>'|,!]/.test(text)

/** 指数に出てくる文字（`e^{z}` の z）を探すための、指数の全部 */
const powers = (text: string) => [...text.matchAll(/\^(?:\{([^{}]*)\}|(\\[a-zA-Z]+|.))/g)].map((m) => m[1] ?? m[2])

/** 文字 `z`（1 字か `\zeta`）が出てくるか。命令の名前の中の字は数えない */
function uses(text: string, z: string): boolean {
  if (z.startsWith('\\')) return new RegExp(String.raw`\\${z.slice(1)}(?![a-zA-Z])`).test(text)
  return text.replace(/\\[a-zA-Z]+/g, ' ').includes(z)
}

/** 括弧の外の + − で 2 つ以上の項に分かれるか */
function sums(text: string): boolean {
  let depth = 0
  return [...text].some((c, k) => {
    depth += '({['.includes(c) ? 1 : ')}]'.includes(c) ? -1 : 0
    return depth === 0 && k > 0 && (c === '+' || c === '-')
  })
}

/** 1 つの複素数の多項式を決める行 `f(z) = z^3 − 2z + 2`・`f(z) = \sum_{k=0}^{4} z^k` か（数の根の図は 2D の複素平面） */
export function isComplexPolynomial(latex: string): boolean {
  const m = /^(?:[a-zA-Z]|\\[a-zA-Z]+)(?:_(?:\w|\{\w+\}))?\((z|w|\\zeta)\)=(.+)$/.exec(tidy(latex))
  if (!m) return false
  const [, z, body] = m
  // 上の端が数の Σ は、有限個の項の足し算
  const opened = body.replace(/^\\sum_\{[a-z]=\d+\}\^(?:\{\d+\}|\d)/, '')
  if (!plain(opened) || !uses(opened, z) || powers(opened).some((p) => uses(p, z))) return false
  // 分母に z があれば、項の足し算でない
  if (/\\[dt]?frac/.test(opened) && [...opened.matchAll(/\\[dt]?frac(?:\{(?:[^{}]|\{[^{}]*\})*\}|\w)(\{(?:[^{}]|\{[^{}]*\})*\}|\w)/g)].some((f) => uses(f[1], z))) return false
  return opened !== body || sums(opened)
}

/** z の 2 次以上の方程式で、係数に x か y のある行 `xz^2 + yz + 1 = 0` か（z の次数が 1 つだけの x² + y² + z² = 1 は除く） */
export function isRootFamily(latex: string): boolean {
  const text = tidy(latex).replace(/,z\\in\\mathbb\{?C\}?$/, '')
  const sides = text.split('=')
  if (sides.length !== 2 || /^z$/.test(sides[0]) || /^z$/.test(sides[1])) return false
  if (!sides.every(plain) || !(uses(text, 'x') || uses(text, 'y'))) return false
  if (powers(text).some((p) => /[xyzw]/.test(p))) return false
  const letters = text.replace(/\\[a-zA-Z]+/g, ' ')
  // f(x) = … の形の定義は除く
  if (/^[a-zA-Z]\([a-z](?:,[a-z])*\)$/.test(sides[0]) || /w/.test(letters)) return false
  const found = new Set([...letters.matchAll(/z(?:\^(?:\{(\d+)\}|(\d)))?/g)].map((m) => Number(m[1] ?? m[2] ?? 1)))
  // (z^2 + x)^2 のように括弧の累乗なら、次数はそのままでは読めないので、z があればよい
  const grouped = /\)\^/.test(letters) && found.size > 0
  return grouped || (found.size > 1 && Math.max(...found) > 1)
}

/** 対数の像の行 `(\ln|z|, \ln|w|)`・`\operatorname{amoeba}(f)`・その集合か（点の上の解の数・所属を聞く行は除く） */
export function isLogImage(latex: string): boolean {
  const text = tidy(latex).replace(/^[A-Z](?:_\w)?=/, '')
  if (/^\\operatorname\{[aA]moeba\}\(/.test(text)) return true
  if (!/^(?:\\\{)?\(/.test(text)) return false
  const from = text.startsWith('\\{') ? 2 : 0
  let depth = 0
  const end = [...text.slice(from)].findIndex((c) => (depth += '({['.includes(c) ? 1 : ')}]'.includes(c) ? -1 : 0) === 0)
  const head = text.slice(from + 1, from + end)
  const rest = text.slice(from + end + 1)
  if (/^=|^\\(?:not)?in(?![a-z])/.test(rest)) return false
  return (head.match(/\\(?:ln|log|operatorname\{Log\})(?:_(?:\{[^{}]*\}|\w))?\|/g) ?? []).length === 2
}

/** その行に出すボタン。もう入れた行は、誤りでも戻せるように */
export function polynomialOf(item: Row): PolynomialPicture | null {
  if (item.param !== undefined || item.integralOf !== undefined || item.regionName !== undefined) return null
  if (item.view?.terms === true) return 'term_arrows'
  if (item.view?.fold === true) return 'root_shadow'
  if (item.view?.amptrop === true) return 'amoebas'
  if (isComplexPolynomial(item.latex)) return 'term_arrows'
  if (isRootFamily(item.latex)) return 'root_shadow'
  return isLogImage(item.latex) ? 'amoebas' : null
}

const KEYS = { term_arrows: 'terms', root_shadow: 'fold', amoebas: 'amptrop' } as const

export const POLYNOMIAL_NAMES: Record<PolynomialPicture, { on: string; back: string; title: string }> = {
  term_arrows: { on: '項を矢印でつなぐ', back: '項の矢印を消します', title: '点 z での各項の値を、頭と尾でつなぎます。閉じない隙間が f(z) で、根では閉じます（丸い点 z をつかめます）' },
  root_shadow: { on: '重根をもつ所を見る', back: '図を閉じて、元の図に戻します', title: '(x, y) の平面に、z の重根をもつ所（判別式 = 0）と、根が無限遠へ発散する所（最高次の係数 = 0）を、別の色で描きます' },
  amoebas: { on: '最大の項の線を重ねる', back: '最大の項の線を消します', title: '絶対値が最大の項が 2 つ並ぶ折れ線を重ねます（像そのものではなく、近似の骨組みです）' },
}

export const polynomialOn = (item: Row, picture: PolynomialPicture): boolean => item.view?.[KEYS[picture]] === true

/** ボタンを押したときの書き換え。調べる点の場所は、閉じても残す */
export const polynomialToggled = (item: Row, picture: PolynomialPicture): Record<string, ViewValue | undefined> => ({ [KEYS[picture]]: polynomialOn(item, picture) ? undefined : true })
