/**
 * 決めていない文字を、スライダーでなく空間の座標にする（$x^2+y^2+z^2+u^2+v^2=1$ → 宣言の行 $(x,y,z,u,v)\in\mathbb R^5$ を足す）。
 * 同じ文字を使う行がほかにあれば、そこで決めていない文字も一緒に（$u^2=x$・$v^2=y$・$z=u+v$ は u, v の両方）。
 * 入れる座標は使っているものだけ（$y=2ax-a^2$ → $(x,y,a)\in\mathbb R^3$ の曲面）
 */
import { calledAsFunction, latexName, prettyName } from './params.ts'

/** 式の行と、そこで決めていない文字 */
export type OpenRow = { latex: string; missing: string[] }

/** 式の空間の次元の上限（core の equation::MAX_DIMS） */
const MOST = 10

/** 命令・添字を除いた文に、文字 c が出てくるか */
const letterIn = (latex: string, c: string): boolean =>
  latex.replace(/\\(?:operatorname|mathrm|text)\{[^}]*\}/g, ' ').replace(/\\[a-zA-Z]+/g, ' ').replace(/_(?:\{[^}]*\}|.)/g, '_').includes(c)

/** 図形の等式・不等式の行か（座標 x, y, z のどれかを使い、集合・矢印・定義 f(x)=… でない） */
const figure = (latex: string): boolean =>
  /[=<>]|\\(?:le|ge|lt|gt|leq|geq)(?![a-zA-Z])/.test(latex) && !/\\(?:in|to|mapsto|lim|sum|int|forall|exists|colon|sim)(?![a-zA-Z])|\\\{|:/.test(latex) && !/^\s*[a-zA-Z](?:_\{?\w+\}?)?\s*(?:\\left)?\([^=]*=/.test(latex) && ['x', 'y', 'z'].some((c) => letterIn(latex, c))

export type AsCoordinates = { label: string; names: string[]; dims: number; latex: string; first: number }

/** 行 at の決めていない文字を座標にする宣言。`first` は、同じ文字を使う行のうち一番上の番号（宣言はその上に足す）。できなければ null */
export function asCoordinates(rows: readonly OpenRow[], at: number): AsCoordinates | null {
  const row = rows[at]
  if (!row || row.missing.length === 0 || !figure(row.latex)) return null
  // 文字を分け合う行へ広げる
  const names = [...row.missing]
  const used = new Set([at])
  for (let grew = true; grew; ) {
    grew = false
    rows.forEach((r, k) => {
      if (used.has(k) || !figure(r.latex) || !r.missing.some((n) => names.includes(n))) return
      used.add(k)
      for (const n of r.missing) if (!names.includes(n)) names.push(n)
      grew = true
    })
  }
  const lines = [...used].map((k) => rows[k].latex)
  // 1 文字（番号つきも可）だけ。f(x) の形の呼び出し・番号つきの w₂ と混ざる行は除く
  if (names.some((n) => !/^(?:[a-zA-Z]\d*|alpha|beta|gamma|delta|zeta|eta|lambda|mu|nu|xi|rho|sigma|tau|omega)$/.test(n) || lines.some((l) => calledAsFunction(l, n)))) return null
  if (lines.some((l) => /w_/.test(l))) return null
  names.sort((a, b) => (a < b ? -1 : 1))
  // 使っていない z・w は入れない（y = 2ax − a² は (x, y, a) の曲面）
  const all = ['x', 'y', ...['z', 'w'].filter((c) => lines.some((l) => letterIn(l, c))), ...names]
  if (all.length > MOST) return null
  return {
    label: `${names.map(prettyName).join(', ')} を座標にする（${all.length} 次元）`,
    names,
    dims: all.length,
    latex: `\\left(${all.map((n) => latexName(n)).join(',')}\\right)\\in\\mathbb{R}^{${all.length}}`,
    first: Math.min(...used),
  }
}
