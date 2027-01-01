// 読めない行の文を、利用者が直せる文にして出す（出す所だけの段。計算エンジンと latex.ts の誤りの文は変えない）。
//
// 行の誤りの文は、画面のほかの所（スライダーを足すボタン・古い誤りの見分け）も形を見て読むので、もとの文は item.error に残し、
// 式の下に出すときだけここを通す。することは 3 つ:
//   1. 行の書き方そのものに、空の枠・閉じていない括弧・右辺の無い等号があれば、それを言う（ほかの誤りは、たいていこの続きで出たもの）
//   2. 決めていない名前の誤りは、その名前と、足す行の形を言う
//   3. 計算エンジンの中だけの書き方（@lim(…)・{vec_A}・⦃…⦄）を、画面の書き方に直す
// まだ打っている途中と分かる行（空の枠・終わりの「=」・閉じる前の括弧）は quiet: 赤い誤りでなく、ふつうの説明の色で出す
import { calledAsFunction, looksLikeProduct, missingParams, nearName, prettyName } from './params.ts'

export interface Trouble {
  text: string
  /** 打っている途中に必ず通る形（誤りの色にしない） */
  quiet: boolean
}

type Token = string
const tokensOf = (latex: string): Token[] => latex.match(/\\[A-Za-z]+|\\.|[^\s]/gsu) ?? []

const SPACE = new Set(['\\,', '\\ ', '\\;', '\\:', '\\!', '\\quad', '\\qquad', '~'])
/** 下と上に書く記号 */
const BIG: Record<string, string> = {
  '\\sum': 'Σ', '\\prod': 'Π', '\\int': '∫', '\\iint': '∬', '\\iiint': '∭', '\\oint': '∮', '\\oiint': '∯', '\\lim': 'lim', '\\limsup': 'lim sup', '\\liminf': 'lim inf',
  '\\bigcup': '⋃', '\\bigcap': '⋂', '\\max': 'max', '\\min': 'min', '\\sup': 'sup', '\\inf': 'inf',
}
/** 後ろに必ず何かが続く記号と、画面での形 */
const NEEDS_RIGHT: Record<string, string> = {
  '=': '=', '<': '<', '>': '>', '\\le': '≤', '\\leq': '≤', '\\ge': '≥', '\\geq': '≥', '\\ne': '≠', '\\neq': '≠', '\\in': '∈', '\\notin': '∉', '\\subset': '⊂', '\\subseteq': '⊆',
  '\\cdot': '·', '\\times': '×', '/': '/', '+': '+', '-': '−', '\\pm': '±', '\\cup': '∪', '\\cap': '∩', '\\land': '∧', '\\lor': '∨', '\\Rightarrow': '⇒', '\\Leftrightarrow': '⇔',
  '\\to': '→', '\\mid': '|', '\\iff': '⇔', '\\setminus': '∖', '\\implies': '⇒', '\\mapsto': '↦', '\\circ': '∘', '\\oplus': '⊕', '\\otimes': '⊗', '\\sim': '∼',
}
const OPEN: Record<string, string> = { '(': ')', '[': ']', '\\{': '}', '\\lbrack': ']', '\\lbrace': '}', '\\langle': '⟩', '\\lfloor': '⌋', '\\lceil': '⌉' }
const CLOSE: Record<string, string> = { ')': '(', ']': '[', '\\}': '{', '\\rbrack': '[', '\\rbrace': '{', '\\rangle': '⟨', '\\rfloor': '⌊', '\\rceil': '⌈' }
/** 閉じる記号 → 開く記号の画面の形 */
const SHOWN: Record<string, string> = { '\\{': '{', '\\lbrack': '[', '\\lbrace': '{', '\\langle': '⟨', '\\lfloor': '⌊', '\\lceil': '⌈' }
const ROUND = new Set([')', ']'])
const SHUT: Record<string, string> = { ')': ')', ']': ']', '\\}': '}', '\\rbrack': ']', '\\rbrace': '}', '\\rangle': '⟩', '\\rfloor': '⌋', '\\rceil': '⌉' }
/** 後ろに引数が要る関数の命令 */
const FUNCTION = /^\\(?:sin|cos|tan|sinh|cosh|tanh|arcsin|arccos|arctan|exp|ln|log|sec|csc|cot|max|min|det|gcd|sqrt|[dt]?frac)$/
/** 空の枠ごとの、書く形の例 */
const EXAMPLE: [RegExp, string][] = [
  [/^lim.* の下/, 'x → 0 のような近づき方を入れてください'],
  [/^[ΣΠ] の下/, 'n = 1 のような始まりの番号を入れてください'],
  [/^[⋃⋂] の下/, 'n = 1 か n ∈ ℕ のような番号の範囲を入れてください'],
  [/^(?:max|min|sup|inf) の下/, 'x ∈ [0, 1] のような範囲を入れてください'],
  [/^[∫∬∭∮∯] の下/, '下の端か、積分する範囲を入れてください'],
  [/^∫ の上/, '上の端を入れてください'],
  [/^[ΣΠ⋃⋂] の上/, '終わりの番号を入れてください'],
]

/** 波括弧の組が、何の枠か（前の字から） */
function slotName(toks: Token[], open: number): string | null {
  let k = open - 1
  const back = (at: number): number => {
    // 1 つ前の組の始まり（at は } の所）
    let d = 0
    for (let i = at; i >= 0; i--) {
      if (toks[i] === '}') d++
      if (toks[i] === '{' && --d === 0) return i
    }
    return -1
  }
  if (k < 0) return null
  if (toks[k] === '^' || toks[k] === '_') {
    const up = toks[k] === '^'
    k--
    // \int_0^{…}・\sum_{…}^{…}: 反対側の枠を飛ばす
    for (let n = 0; n < 2 && k >= 0; n++) {
      if (BIG[toks[k]]) return `${BIG[toks[k]]} の${up ? '上' : '下'}`
      const from = toks[k] === '}' ? back(k) : k
      if (from > 0 && /^[_^]$/.test(toks[from - 1])) k = from - 2
    }
    return up ? '指数' : '添字'
  }
  if (/^\\[dt]?frac$/.test(toks[k])) return '分子'
  if (toks[k] === '\\sqrt' || toks[k] === ']') return '根号の中'
  if (toks[k] === '}') {
    const first = back(k)
    if (first > 0 && /^\\[dt]?frac$/.test(toks[first - 1])) return '分母'
  }
  return null
}

function emptySlot(toks: Token[]): string | null {
  for (let k = 0; k < toks.length; k++) {
    if (toks[k] === '\\placeholder') {
      const own = toks[k - 1] === '{' ? slotName(toks, k - 1) : null
      // 範囲を下だけに書いた積分・和の、上の空の枠は、書かなくてよい枠なので言わない
      return own ? `${own}がまだ空です` : '式の中に、空の枠が残っています'
    }
    if (toks[k] === '{' && toks[k + 1] === '}') {
      const own = slotName(toks, k)
      if (own) return `${own}がまだ空です`
    }
  }
  return null
}

/** 閉じていない括弧・開いていない括弧。[0,1)・(0,1] は組と見て、]0,1[ は見ない */
function bracket(toks: Token[]): Trouble | null {
  const plain = (t: Token | undefined) => t !== undefined && (t in OPEN || t in CLOSE)
  // 波括弧の組ごとに、別の段で数える
  const stack: { open: Token[] }[] = [{ open: [] }]
  // 「(」が抜けて「)」が「[」の相手になった（[(0,1),0,2)]）ことがあるか
  let mixed = false
  const orphan = (t: Token): Trouble => ({ text: `「${CLOSE[t]}」が無いのに「${SHUT[t]}」があります。「${CLOSE[t]}」を書き足すか「${SHUT[t]}」を消してください`, quiet: false })
  const left = (o: Token): Trouble => ({ text: `「${SHOWN[o] ?? o}」を閉じる「${OPEN[o]}」を書き足してください`, quiet: true })
  for (let k = 0; k < toks.length; k++) {
    let t = toks[k]
    if (t === '\\text' || t === '\\operatorname' || t === '\\mathrm') {
      // 名前・文字列の中は見ない
      if (toks[k + 1] === '{') while (k < toks.length && toks[k] !== '}') k++
      continue
    }
    if (t === '\\begin' || t === '\\end') return null
    if (t === '{') {
      stack.push({ open: [] })
      continue
    }
    if (t === '}') {
      const rest = stack.pop()?.open ?? []
      if (rest.length) return left(rest[rest.length - 1])
      if (!stack.length) return null
      continue
    }
    const now = stack[stack.length - 1].open
    if (t === '\\left' || t === '\\right') {
      const next = toks[++k]
      // \left. … \right| は代入の記号、\left\{ … \right. は場合分け
      if (next === '.' && t === '\\right' && now.length && now[now.length - 1] !== '\\{') return left(now[now.length - 1])
      if (next === '|' || next === '\\|' || next === '\\vert' || next === '\\Vert' || next === '.') {
        // 絶対値の中で括弧が余っていれば、そこが閉じていない
        if (t === '\\left') now.push('|')
        else {
          const o = now.pop()
          if (o !== undefined && o !== '|' && !(next === '.' || o === '.')) return left(o)
        }
        continue
      }
      if (!plain(next)) return null
      t = next
    }
    if (t in OPEN) now.push(t)
    else if (t in CLOSE) {
      const o = now.pop()
      // ]0,1[ の書き方があるので、後ろに角括弧の続く「]」は見ない
      if (o === undefined) return mixed ? orphan(')') : SHUT[t] === ']' && toks.slice(k + 1).some((u) => u === '[' || u === ']') ? null : orphan(t)
      if (o === '|') return orphan(t)
      const [pair, shut] = [OPEN[o], SHUT[t]]
      if (pair === shut) continue
      if (!ROUND.has(pair) || !ROUND.has(shut)) return ROUND.has(shut) ? orphan(t) : left(o)
      mixed ||= pair === ']'
    }
  }
  const rest = stack.flatMap((s) => s.open).filter((o) => o !== '|')
  return rest.length ? left(rest[rest.length - 1]) : null
}

/** 終わりの記号の後ろに何も無い行 `y=`・`x^2+` と、左側の無い `=3` */
function dangling(toks: Token[]): Trouble | null {
  const own = toks.filter((t) => !SPACE.has(t))
  const last = own[own.length - 1]
  // 内部 A^\circ・単元群 F^\times・0^+ の上付きは、書けている
  if (own.length > 1 && last !== undefined && last in NEEDS_RIGHT && !/^[_^]$/.test(own[own.length - 2])) return { text: `「${NEEDS_RIGHT[last]}」の後ろがまだありません。続きを書いてください`, quiet: true }
  // f(x)=x^2\sin のように、関数の名前だけで終わっている
  if (last !== undefined && FUNCTION.test(last)) return { text: `${last.slice(1).replace(/^[dt]?frac$/, '分数').replace('sqrt', '根号')} の中身がまだありません。続きを書いてください`, quiet: true }
  // x^\right) のように、閉じる括弧の前で切れている
  const cut = own.findIndex((t, k) => (t === '^' || t === '_') && /^\\right$|^[)}\]]$/.test(own[k + 1] ?? ''))
  if (cut >= 0) return { text: `${own[cut] === '^' ? '指数' : '添字'}がまだありません。続きを書いてください`, quiet: true }
  if (last === '^' || last === '_') return { text: `${last === '^' ? '指数' : '添字'}がまだありません。続きを書いてください`, quiet: true }
  const first = own[0]
  if (own.length > 0 && first !== undefined && /^(=|<|>|\\leq?|\\geq?|\\in)$/.test(first)) return { text: `「${NEEDS_RIGHT[first]}」の左側がありません（例: y ${NEEDS_RIGHT[first]} …）`, quiet: false }
  return null
}

/** 分母の枠がまだ無い \frac{1} */
function halfFraction(toks: Token[]): boolean {
  return toks.some((t, k) => {
    if (!/^\\[dt]?frac$/.test(t)) return false
    if (toks[k + 1] !== '{') return toks[k + 1] === undefined || toks[k + 1] === '\\right'
    let d = 0
    for (let i = k + 1; i < toks.length; i++) {
      if (toks[i] === '{') d++
      if (toks[i] === '}' && --d === 0) return toks[i + 1] === undefined || /^(?:\\right|[)}\]&])$/.test(toks[i + 1])
    }
    return false
  })
}

/** 「値が無い」という誤りのとき、値の無い所: (x,)・e^{-}・h() */
function missingValue(toks: Token[]): string | null {
  const own = toks.filter((t) => !SPACE.has(t) && t !== '\\left' && t !== '\\right')
  for (let k = 0; k + 1 < own.length; k++) {
    if (!/^(?:[)}\],]|\\[}])$/.test(own[k + 1])) continue
    if (FUNCTION.test(own[k])) return `${own[k].slice(1)} の中身がまだありません。続きを書いてください`
    if (own[k] === ',') return '「,」の後ろに値がありません。続きを書くか「,」を消してください'
    if (own[k] in NEEDS_RIGHT) return `「${NEEDS_RIGHT[own[k]]}」の後ろに値がありません。続きを書いてください`
    if (own[k] === '(' && own[k + 1] === ')') return '括弧 ( ) の中がまだ空です。式を入れてください'
  }
  return null
}

/** 行の書き方そのものにある、空の枠・括弧・途中の等号。無ければ null */
export function unfinished(latex: string): Trouble | null {
  const toks = tokensOf(latex)
  const empty = emptySlot(toks)
  if (empty) return { text: `${empty}。${EXAMPLE.find(([r]) => r.test(empty))?.[1] ?? '式を入れてください'}`, quiet: true }
  const late = dangling(toks)
  if (late) return late
  if (halfFraction(toks)) return { text: '分母がまだありません。続きを書いてください', quiet: true }
  return bracket(toks)
}

/** 番号・個数に使うことの多い文字（例の値を整数にする） */
const WHOLE = /^[nmkNMK]\d*$/
/** 座標の文字（値の行を足すのでなく、使える所が決まっている） */
const COORDINATE = /^(?:[xyzw]|w\d+)$/

/** 決めていない名前 name の誤りの文。rest は、計算エンジンが足した案内（「。」の後ろ） */
function undefinedName(name: string, allowed: string, latex: string, names: string[]): string {
  const near = nearName(`変数 '${name}' はここでは使えません`)
  const shown = prettyName(name)
  const vector = /^vec_?(.+)$/.exec(name)?.[1]
  if (vector) return `ベクトル ${prettyName(vector)} の値がありません。${prettyName(vector)} = (1, 0) のような行を足してください`
  if (COORDINATE.test(name)) {
    return allowed ? `ここでは文字 ${shown} を使えません。使える文字は ${allowed} です` : `ここでは文字 ${shown} を使えません。数か、値を決めた文字で書いてください`
  }
  if (near) return `名前 ${shown} が決まっていません。${near} の書き間違いなら直し、自分で決めるなら ${shown} = … の行を足してください`
  if (calledAsFunction(latex, name) && !looksLikeProduct(latex, name)) return `関数 ${shown} が決まっていません。${shown}(x) = … の行を足してください`
  const all = [name, ...names.filter((n) => n !== name && !COORDINATE.test(n))]
  return `文字 ${all.map(prettyName).join(', ')} の値がありません。${shown} = ${WHOLE.test(name) ? 3 : 1} のような行を足してください`
}

/** 計算エンジンの中だけの書き方を、画面の書き方に */
export function screenText(text: string): string {
  return text
    .replace(/（\d+文字目）/g, '')
    .replace(/\{(vec|hat|bar|tilde|dot)_([^{}\s]+)\}|\b(vec|hat|bar|tilde|dot)_([A-Za-z]\w*)/g, (_, a, b, c, d) => (b ?? d) + { vec: '\u20d7', hat: '\u0302', bar: '\u0304', tilde: '\u0303', dot: '\u0307' }[(a ?? c) as 'vec'])
    .replace(/\bcal_([A-Z])/g, (_, c) => String.fromCodePoint({ B: 0x212c, E: 0x2130, F: 0x2131, H: 0x210b, I: 0x2110, L: 0x2112, M: 0x2133, R: 0x211b }[c as 'B'] ?? 0x1d49c + c.charCodeAt(0) - 65))
    .replace(/⦃/g, '{').replace(/⦄/g, '}').replace(/∣/g, ' | ')
    .replace(/_\((\w+)\)/g, '_$1')
    .replace(/\{([A-Za-z]{2,}\d*)\}/g, (_, n) => prettyName(n))
    .replace(/([∀∃])([a-z]{2,})/g, (_, q, n) => q + prettyName(n))
    .replace(/^ の両側に/, '演算の記号の両側に')
    .replace(/\\to /g, '→ ').replace(/ ?\\quad ?/g, ' ')
    .replace(/@([a-z]+)/g, '$1')
    .replace(/ {2,}/g, ' ')
}

/** 行の誤り `error` を、式の下に出す文にする。`names` は、同じ式で決めていない名前の全部 */
export function rowTrouble(error: string, latex: string, names: string[] = []): Trouble {
  // 決めた行の無い名前（core/src/missing_rows.rs が後ろに足す）は、先に出す
  const [told, forgotten] = error.split('。なお、')
  if (forgotten) return unfinished(latex) ?? { text: `${screenText(forgotten)}（${screenText(told)}）`, quiet: false }
  const broken = unfinished(latex)
  if (broken) return broken
  const gap = /^(?:ここに値が必要です|式が途中で終わっています)/.test(error) ? missingValue(tokensOf(latex)) : null
  if (gap) return { text: gap, quiet: true }
  const shut = /^閉じ括弧 '(.)' が必要です/.exec(error)?.[1]
  if (shut) return { text: `閉じる括弧が足りません。「${shut}」を書き足してください`, quiet: false }
  // 命令と文字がくっついた \sinx
  const glued = /^\\([A-Za-z]+) はまだ使えません/.exec(error)?.[1]
  const head = glued && /^(sin|cos|tan|exp|ln|log|cdot|times|pi|in|mid|le|ge|to)(?=[A-Za-z])/.exec(glued)?.[1]
  if (glued && head) return { text: `\\${glued} という命令はありません。\\${head} ${glued.slice(head.length)} のように、間を空けてください`, quiet: false }
  const m = /^([^']*)変数 '([^']+)' はここでは使えません(?:（([^（）]*(?:（[^（）]*）[^（）]*)*)）)?(.*)$/su.exec(error)
  if (m && missingParams(error).length + Number(COORDINATE.test(m[2])) > 0) {
    const [, before, name, note = '', rest] = m
    const allowed = /^使える変数: (.*)$/.exec(note)?.[1] ?? ''
    // 「初項 a_1 を定義してください」のように、何を足すかまで分かっている文
    const own = note !== '' && !allowed && !/^(?:この式では変数を使えません|パラメータとして定義してください|パラメータとして定義するか、条件で入力変数の範囲を指定してください)$/.test(note)
    const say = own ? `${prettyName(name)} が決まっていません（${note}）` : undefinedName(name, allowed, latex, names)
    return { text: screenText(before + say + (own || !rest ? rest : /^。/.test(rest) ? rest : '')), quiet: false }
  }
  // 添字を外した・付け忘れた数列の項、引数の足りない sn(x)、読めない所で使った命令
  const index = /^(\S+?)_\(…\) の添字: \1 が定義されていません/.exec(error)?.[1]
  if (index) return { text: `番号の付いた ${screenText(index)} が決まっていません。数列なら ${screenText(index)}_n = … の行、ベクトル・行列なら ${screenText(index)} = … の行を足してください`, quiet: false }
  const jacobi = /jacobi(SN|CN|DN) の引数は 2 個です/.exec(error)?.[1]?.toLowerCase()
  if (jacobi) return { text: `${jacobi} はヤコビの楕円関数で、${jacobi}(x, 0.5) のように引数が 2 個要ります${jacobi === 'sn' ? '。正弦なら sin と書いてください' : jacobi === 'cn' ? '。余弦なら cos と書いてください' : ''}`, quiet: false }
  if (/^変数 'one_/.test(error)) return { text: '指示関数には、\\mathbf{1}_A(x) のように引数を書いてください', quiet: false }
  const op = /^@(\w+) はまだ使えません$/.exec(error)?.[1]
  if (op) return { text: `${op}(…) の、この書き方は読めません。括弧の中の書き方か、使う所を見直してください`, quiet: false }
  return { text: screenText(error), quiet: false }
}
