import { markOf, type Mark } from './sampleMarks.ts'

const normalize = (s: string) => s.normalize('NFKC').toLowerCase().replaceAll('−', '-')
  .replace(/[ァ-ヶ]/g, c => String.fromCharCode(c.charCodeAt(0) - 0x60))
  // 「4 次元」と「4次元」は同じ言葉
  .replace(/(\d)\s+次元/g, '$1次元')

// 表示用の命令を取り除き、sin(x) や x^2 でも LaTeX の式を探せるようにする。
function formula(s: string): string {
  return normalize(s).replace(/\\(?:left|right|operatorname|mathrm)\b/g, '')
    .replace(/\\(?:cdot|times)\b|[×·]/g, '*')
    .replaceAll('π', 'pi').replaceAll('θ', 'theta').replaceAll('√', 'sqrt')
    .replace(/[\\{}\s]/g, '')
    .replace(/(sin|cos|tan|ln|log|sqrt)\(([a-z])\)/g, '$1$2')
}

/** marks はサンプルの目印（文書 38 の SG3）。目印の名前（4次元・3D・動く・音）を打ったときだけ調べる */
export function matches(query: string, label: string, title: string, items: { latex: string }[] = [], marks: () => readonly Mark[] = () => []): boolean {
  if (!query.trim()) return true
  const text = normalize(title + ' ' + label)
  return normalize(query.trim()).split(/\s+/).every(term => {
    if (text.includes(term)) return true
    const mark = markOf(term)
    if (mark && marks().includes(mark)) return true
    const needle = formula(term)
    return needle.length > 0 && items.some(item => formula(item.latex).includes(needle))
  })
}

/** 絞り込みの選択肢の値 */
export type Category = '' | `目印:${string}` | `分野:${string}` | `欄:${string}`

export function inCategory(category: Category, field: string, title: string, marks: () => readonly Mark[]): boolean {
  if (!category) return true
  const at = category.indexOf(':')
  const [kind, name] = [category.slice(0, at), category.slice(at + 1)]
  if (kind === '目印') return marks().some((m) => m === name)
  return name === (kind === '分野' ? field : title)
}
