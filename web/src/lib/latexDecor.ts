// 色・背景色・字の大きさは、式の意味に関係しない。取り除いて中身だけにする（貼り付けた LaTeX や、
// 前の右クリックメニューで付いてしまった飾りがあっても、式として読めるように）。
// 枠は別: \boxed{x+1} はキーボードにもあり、ひとまとまり (x+1) と読むので残し、ほかの書き方の枠も \boxed にそろえる

/** 命令 → 引数の数（最後の 1 つが中身。`[…]` は数に入れない） */
const WRAPPERS: Record<string, number> = {
  textcolor: 2, mathcolor: 2, colorbox: 2, fcolorbox: 3, bbox: 1, fbox: 1, framebox: 1,
}
/** 中身を持たず、後ろの全部に効く命令 → 引数の数 */
const SWITCHES: Record<string, number> = {
  color: 1, tiny: 0, scriptsize: 0, footnotesize: 0, small: 0, normalsize: 0, large: 0, Large: 0, LARGE: 0, huge: 0, Huge: 0,
}
const DECOR = new RegExp(String.raw`\\(?:${[...Object.keys(WRAPPERS), ...Object.keys(SWITCHES)].join('|')})(?![a-zA-Z])`)
/** 中身を普通の字として書く命令。中の `$…$` は、もう一度数式になる */
const TEXT_BODY = new Set(['colorbox', 'fcolorbox', 'fbox', 'framebox'])

const FRAMES = new Set(['fcolorbox', 'fbox', 'framebox'])

export const isDecorated = (latex: string): boolean => DECOR.test(latex)

/** k から始まる引数 `{…}`・1 つの記号の [中身, 次の位置]。閉じていなければ null */
function argument(s: string, k: number): [string, number] | null {
  while (/\s/.test(s[k] ?? '')) k++
  if (k >= s.length || s[k] === '}') return null
  if (s[k] !== '{') {
    const one = /^(?:\\(?:[a-zA-Z]+|.)|.)/s.exec(s.slice(k))![0]
    return [one, k + one.length]
  }
  for (let j = k, depth = 0; j < s.length; j++) {
    if (s[j] === '\\') j++
    else if (s[j] === '{') depth++
    else if (s[j] === '}' && --depth === 0) return [s.slice(k + 1, j), j + 1]
  }
  return null
}

/**
 * 合同式の法を波括弧に入れる: `\pmod n` → `\pmod{n}`。MathLive は、波括弧の無い 1 文字の法を `\pmodn` とつなげて書き出すので、
 * つながったもの（前に保存した行・貼り付けた行）もほどく
 */
export function bracedModulus(latex: string): string {
  return latex.includes('\\pmod') ? latex.replace(/\\pmod(?:\s*([a-zA-Z])(?![a-zA-Z])|\s*(\d)(?!\d))/g, (_, a, d) => `\\pmod{${a ?? d}}`) : latex
}

/**
 * `a\equiv b\bmod n`・`a\equiv b\mod n` は合同式なので `\pmod{n}` と読む。`a=b\bmod n`・`a\bmod n\equiv b` の `\bmod` は余りのまま。
 * 法は、同じ深さの区切り（関係の記号・`,`・閉じ括弧・`\land` など）の手前まで
 */
export function congruenceModulus(latex: string): string {
  if (!latex.includes('\\equiv') || !/\\b?mod(?![a-zA-Z])/.test(latex)) return latex
  const tokens = [...latex.matchAll(/\\[a-zA-Z]+|\\.|[^\\]/gs)]
  const text = (k: number) => tokens[k]?.[0] ?? ''
  const at = (k: number) => tokens[k]?.index ?? latex.length
  let out = ''
  let from = 0
  for (let k = 0; k < tokens.length; k++) {
    if (text(k) !== '\\equiv') continue
    let depth = 0
    let mod = -1
    let j = k + 1
    for (; j < tokens.length; j++) {
      const t = text(j)
      if (t === '\\left') {
        depth++
        j++
      } else if (t === '\\right') {
        if (depth === 0) break
        depth--
        j++
      } else if ('([{'.includes(t) || t === '\\{') depth++
      else if (')]}'.includes(t) || t === '\\}') {
        if (depth === 0) break
        depth--
      } else if (depth === 0 && (STOPS.has(t) || (/^\\(bmod|mod|pmod)$/.test(t) && mod >= 0))) break
      else if (depth === 0 && (t === '\\bmod' || t === '\\mod')) mod = j
      else if (depth === 0 && t === '\\pmod') {
        mod = -1
        break
      }
    }
    const n = mod < 0 ? '' : latex.slice(at(mod + 1), at(j)).trim()
    if (n) {
      out += `${latex.slice(from, at(mod))}\\pmod{${n}}`
      from = at(j)
    }
    k = j - 1
  }
  return out + latex.slice(from)
}
const STOPS = new Set([
  ',', ';', '=', '<', '>', '&', ':', '|', '∣', '\\\\', '\\cr', '\\equiv', '\\mid', '\\ne', '\\neq', '\\le', '\\leq', '\\ge', '\\geq', '\\land', '\\wedge', '\\lor', '\\vee', '\\iff', '\\implies',
  '\\Leftrightarrow', '\\Longleftrightarrow', '\\Rightarrow', '\\Longrightarrow', '\\quad', '\\qquad', '\\text', '\\colon', '\\end', '\\middle', '\\rbrace',
])

/** 飾りを取り除いた LaTeX。飾りが無ければ、同じ文字列をそのまま返す */
export function plainLatex(latex: string): string {
  if (!isDecorated(latex)) return latex
  let out = ''
  for (let k = 0; k < latex.length; ) {
    const name = latex[k] === '\\' ? (/^\\([a-zA-Z]+|.)/s.exec(latex.slice(k))?.[1] ?? '') : ''
    const count = Object.hasOwn(WRAPPERS, name) ? WRAPPERS[name] : Object.hasOwn(SWITCHES, name) ? SWITCHES[name] : null
    if (count === null) {
      const n = name ? name.length + 1 : 1
      out += latex.slice(k, k + n)
      k += n
      continue
    }
    let at = k + name.length + 1
    let body = ''
    let whole = true
    let framed = FRAMES.has(name)
    for (let n = 0; n < count; n++) {
      // 色の種類・箱の設定 [rgb]・[border:1px]
      const option = /^\s*\[[^\]]*\]/.exec(latex.slice(at))
      if (option) {
        at += option[0].length
        framed ||= name === 'bbox' && option[0].includes('border')
      }
      const got = argument(latex, at)
      if (!got) {
        whole = false
        break
      }
      ;[body, at] = got
    }
    if (!whole) return latex // 打っている途中など、閉じていない式は触らない
    if (Object.hasOwn(WRAPPERS, name)) {
      const inner = TEXT_BODY.has(name) ? body.replace(/^\s*\$(.*)\$\s*$/s, '$1') : body
      // 後ろの字と名前がつながらないように（\pi の後ろの x）。指数などが付くものは、まとまりのまま
      const text = plainLatex(inner)
      if (framed) out += `\\boxed{${text}}`
      else out += /^\s*[_^]/.test(latex.slice(at)) && !/^(?:[a-zA-Z0-9]|\\[a-zA-Z]+)$/.test(text.trim()) ? `{${text}}` : text
      if (/\\[a-zA-Z]+$/.test(out) && /^[a-zA-Z]/.test(latex.slice(at))) out += ' '
    } else if (/\\[a-zA-Z]+$/.test(out) && /^\s*[a-zA-Z]/.test(latex.slice(at))) out += ' '
    else at += /^\s*/.exec(latex.slice(at))![0].length
    k = at
  }
  return out
}

/** ∀ の範囲の回転の集まり `\in SO(2)` は、文字 S と O の積でなく 1 つの名前（`\operatorname{SO}`） */
export function turningGroup(latex: string): string {
  return latex.includes('\\forall') ? latex.replace(/(\\in(?![A-Za-z])\s*)SO(?=\s*(?:\\left\s*)?\()/g, '$1\\operatorname{SO}') : latex
}
