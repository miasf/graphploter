// 自分で決めた演算の宣言の行の名前（文書 43 の OP1）。計算の前の行・隠した行を、定義としてほかの行へ渡すため。
// 計算エンジンの core/src/operations.rs の Key::page と同じ字にする: 添字が先（G⋆・K+・⊕・op・∗）

const OPERAND = String.raw`(?:[a-zA-Z](?:_\d+)?|\([a-zA-Z](?:_\d+)?(?:\s*,\s*[a-zA-Z](?:_\d+)?)*\))`
const SIGN = String.raw`([⋆⊞⊠⋄⊖⊗⊓⊔•⊛⊕⊙△∘⊘]|\{[A-Za-z]+\})(?:_\((\w+)\))?`
const INDEXED = String.raw`([-+*×/])_\((\w+)\)`
const TYPED = new RegExp(String.raw`^@op\((?:${SIGN}|${INDEXED});`)
const INFIX = new RegExp(String.raw`^(${OPERAND})\s*(?:${SIGN}|${INDEXED})\s*(${OPERAND})\s*=(.*)$`, 's')
/** ⋆(x,y)=…。{Cov}(X,Y)=… は、ふつうの関数の定義 */
const PREFIX = new RegExp(String.raw`^(?!\{)${SIGN}\s*\(([a-z]),\s*([a-z])\)\s*=(.*)$`, 's')
/** 宣言が無くても意味のある記号。∀ の行は宣言でなく文、大文字の行は集合・行列の等式 */
const MEANING = new Set(['⊗', '•', '⊛', '⊕', '⊙', '△', '∘'])

const page = (sign: string, of?: string) => (of ?? '') + sign.replace(/[{}]/g, '')
const letters = (t: string): string[] => t.match(/[a-zA-Z](?:_\d+)?/g) ?? []

/** 行が演算の宣言なら、その名前。ちがえば null */
export function operationDefinition(source: string): string | null {
  const typed = TYPED.exec(source.trim())
  if (typed) return page(typed[1] ?? typed[3], typed[2] ?? typed[4])
  const text = source.trim().replace(/^(?:@forall\([^()]*\)\s*)+/, '')
  const claim = text !== source.trim()
  const body = claim && /^\(.*\)$/s.test(text) ? text.slice(1, -1) : text
  const postfix = /^([a-z](?:_\d+)?)\^\(∗\)\s*=(.*)$/s.exec(body)
  if (postfix) return letters(postfix[2]).includes(postfix[1]) ? '∗' : null
  const prefix = PREFIX.exec(body)
  if (prefix) return page(prefix[1], prefix[2])
  const m = INFIX.exec(body)
  if (!m) return null
  const [sign, of] = [m[2] ?? m[4], m[3] ?? m[5]]
  const names = [...letters(m[1]), ...letters(m[6])]
  // e・i は数の定数。a⋆e=a は公理の行（operationAxioms.ts）
  if (names.some((n) => n === 'e' || n === 'i')) return null
  if (new Set(names).size !== names.length || /[<>≤≥≠]=?|(?<![<>])=/.test(m[7].replace(/\([^()]*\)/g, ''))) return null
  if (!names.some((n) => m[7].includes(n)) || m[7].includes(of === undefined ? sign : `${sign}_(${of})`)) return null
  if (of === undefined && MEANING.has(sign) && (claim || /[A-Z]/.test(m[1] + m[6]) || /[∧∨¬∩∪∖]/.test(m[7]))) return null
  return page(sign, of)
}
