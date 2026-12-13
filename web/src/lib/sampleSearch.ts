const normalize = (s: string) => s.normalize('NFKC').toLowerCase()

export function matches(query: string, label: string, title: string): boolean {
  const text = normalize(title + ' ' + label)
  return normalize(query.trim()).split(/\s+/).every(term => text.includes(term))
}
