const normalize = (s: string) => s.normalize('NFKC').toLowerCase().replaceAll('−', '-')
  .replace(/[ァ-ヶ]/g, c => String.fromCharCode(c.charCodeAt(0) - 0x60))

// 表示用の命令を取り除き、sin(x) や x^2 でも LaTeX の式を探せるようにする。
function formula(s: string): string {
  return normalize(s).replace(/\\(?:left|right|operatorname|mathrm)\b/g, '')
    .replace(/\\(?:cdot|times)\b|[×·]/g, '*')
    .replaceAll('π', 'pi').replaceAll('θ', 'theta').replaceAll('√', 'sqrt')
    .replace(/[\\{}\s]/g, '')
    .replace(/(sin|cos|tan|ln|log|sqrt)\(([a-z])\)/g, '$1$2')
}

export function matches(query: string, label: string, title: string, items: { latex: string }[] = []): boolean {
  if (!query.trim()) return true
  const text = normalize(title + ' ' + label)
  return normalize(query.trim()).split(/\s+/).every(term => {
    if (text.includes(term)) return true
    const needle = formula(term)
    return needle.length > 0 && items.some(item => formula(item.latex).includes(needle))
  })
}
