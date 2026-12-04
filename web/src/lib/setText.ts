/**
 * 集合の境界の数を文にする（文書 11 docs/plan-set-boundary.md の PT0・D11、点を調べる PT1・D12）。
 * 計算エンジンは数だけ返す（MeshResult.set_info。2.9 の並び）。文は画面側で組み立てる（topologyText.ts と同じ形）。
 *
 * set_info の並び: [開閉 (0 開かつ閉 / 1 開 / 2 閉 / 3 どちらでもない), 境界の長さ, そのうち集合に入る分,
 *                  薄い部分の長さ, 切れ目の長さ, 白丸の数, 黒丸の数, 表示範囲の端で切れたか 0/1, …（PT2 で足す）]
 * 点を調べた結果（PT1）は別の並び MeshResult.set_probe（[[`probeText`]]）、連結成分（PT2）は MeshResult.set_components（[[`componentsText`]]）
 */

/** 判定はいつも数値なので、文の最後に必ず付ける（2.7） */
export const SET_TEXT_NOTE = '（表示範囲の中で・数値で判定）'

/** 開・閉の 1 行目 */
const OPEN_CLOSED = [
  '開かつ閉（境界が無い）',
  '開集合（境界を含まない）',
  '閉集合（境界を全部含む）',
  '開でも閉でもない（境界の一部だけ含む: 実線の部分）',
]

/** 長さの数（有効数字 4 桁。18.84955… → 18.85） */
function num(v: number): string {
  if (Math.abs(v) < 1e-9) return '0'
  const s = v.toPrecision(4)
  return String(Number(s))
}

/**
 * 集合の境界の文（行ごと）。`paint`（⚙「内部・境界・外部を塗り分ける」）なら長さ・印・薄い部分・端で切れたかも出し、
 * そうでなければ、集合の書き方の行（`isSetRow`）にだけ 1 行目（開・閉）を出す。ふつうの不等式の行で塗り分けもしないなら空。
 * `components`（⚙「連結成分を数える」の結果。MeshResult.set_components の並び。PT2）があれば、その文（[[`componentsText`]]）を、
 * `probe`（⚙「点を調べる」の結果。MeshResult.set_probe の並び。PT1）があれば、その文（[[`probeText`]]）を後ろに足す（3D は判定の文が無く、点の文だけ）
 */
export function setText(
  info: ArrayLike<number> | undefined,
  opts: { paint: boolean; isSetRow: boolean; probe?: ArrayLike<number>; components?: ArrayLike<number> },
): string[] {
  const lines = [...openClosedLines(info, opts), ...componentsText(opts.components), ...probeText(opts.probe)]
  if (lines.length > 0) lines[lines.length - 1] += SET_TEXT_NOTE
  return lines
}

/** 開・閉の判定の文（最後の注は付けない） */
function openClosedLines(info: ArrayLike<number> | undefined, opts: { paint: boolean; isSetRow: boolean }): string[] {
  if (!info || info.length < 8) return []
  if (!opts.paint && !opts.isSetRow) return []
  const kind = Math.round(info[0])
  const first = OPEN_CLOSED[kind]
  if (first === undefined) return []
  const lines = [first]
  if (opts.paint) {
    const [len, inside, thin, crack, holes, marks, cut] = [info[1], info[2], info[3], info[4], info[5], info[6], info[7]]
    if (len > 0) lines.push(`境界の長さ ${num(len)}（うち集合に入る分 ${num(inside)}）`)
    if (holes > 0) lines.push(`白丸 ${holes} 個: 集合に入らない点`)
    if (marks > 0) lines.push(`黒丸 ${marks} 個: 集合に入る点`)
    if (thin > 0) lines.push('内部の無い線があります（実線だけで、両側は集合の外）')
    if (crack > 0) lines.push('集合から抜いた線があります（破線だけで、両側は集合の中）')
    if (cut === 1) lines.push('表示範囲の端で切れています（端は境界に数えていません）')
  }
  return lines
}

/**
 * 連結成分の文（文書 11 の PT2・D13。最後の注は付けない）。`comp` は MeshResult.set_components の並び:
 * [成分の数, 穴の数, 表示範囲の端で切れている成分の数, 小さすぎて数えていない部分の数, 横の升の数, 縦の升の数]
 */
export function componentsText(comp: ArrayLike<number> | undefined): string[] {
  if (!comp || comp.length < 6) return []
  const [count, holes, cut, tiny, w, h] = Array.from(comp, (v) => Math.round(v))
  const lines = [`連結成分 ${count} 個・穴 ${holes} 個（升 ${w} × ${h} で数えた近似）`]
  if (count > 8) lines.push(`9 個目からの成分は、同じ薄い灰色で塗っています`)
  if (cut > 0) lines.push(`表示範囲の端で切れている成分 ${cut} 個（表示範囲の外でつながっているかもしれません）`)
  if (tiny > 0) lines.push(`小さすぎて数えていない部分 ${tiny} 個（升 4 個以下。薄い灰色）`)
  return lines
}

/** 座標・半径の数（有効数字 6 桁まで。0.5 → 0.5、1/3 → 0.333333） */
function coord(v: number): string {
  if (Math.abs(v) < 1e-12) return '0'
  return String(Number(v.toPrecision(6)))
}

/** 距離の種類（MeshResult.set_probe の 5 つ目。2 は d₂、1 は d₁、0 は d∞）の名前と、球の形（2D・3D） */
export const PROBE_METRICS = [
  { value: 2, name: 'd₂', shape2: '円', shape3: '球' },
  { value: 1, name: 'd₁', shape2: 'ひし形', shape3: '八面体' },
  { value: 0, name: 'd∞', shape2: '正方形', shape3: '立方体' },
] as const

/**
 * 点を調べた文（文書 11 の PT1・D12。最後の注は付けない）。`probe` は MeshResult.set_probe の並び:
 * [p の x, y, z, 半径 ε, 距離の種類, 位置 (0 内点 / 1 境界点 / 2 外点), 境界までの距離（無ければ Infinity）, 入るか 0/1, 次元 2/3, 距離が近似か 0/1]。
 * 1 行目は判定と、内点・外点なら境界までの距離（その距離以下の ε なら球がまるごと V の中・外）。2 行目は今の ε での B(p, ε) の様子
 */
export function probeText(probe: ArrayLike<number> | undefined): string[] {
  if (!probe || probe.length < 10) return []
  const [x, y, z, eps, metric, place, dist, member, dims, approx] = Array.from(probe)
  const p = `p = (${(dims === 3 ? [x, y, z] : [x, y]).map(coord).join(', ')})`
  const m = PROBE_METRICS.find((k) => k.value === metric) ?? PROBE_METRICS[0]
  // 距離の種類は d₂ のときは書かない
  const which = m.value === 2 ? '' : `（${m.name}）`
  const d = Number.isFinite(dist) ? (approx === 1 ? `約 ${num(dist)}（境界の面のメッシュの頂点まで。近似）` : num(dist)) : ''
  const now = `今の ε = ${coord(eps)}${which}: `
  const has = member === 1 ? '集合に入る' : '集合に入らない'
  switch (Math.round(place)) {
    case 0:
      if (!d) return [`${p} は内点（${has}）。表示範囲の中に境界は無い`, `${now}B(p, ε) ⊂ V`]
      return [
        `${p} は内点（${has}）。境界までの距離${which} ${d}（ε ≤ ${num(dist)} なら B(p, ε) ⊂ V）`,
        now + (eps <= dist ? 'B(p, ε) ⊂ V' : 'B(p, ε) は V でない点も含む（ε が境界までの距離より大きい）'),
      ]
    case 1:
      return [
        `${p} は境界点（${has}）。どんなに小さい ε でも、B(p, ε) は V の点と V でない点を含む`,
        `${now}B(p, ε) は V の点と V でない点を含む`,
      ]
    case 2:
      if (!d) return [`${p} は外点（${has}）。表示範囲の中に境界は無い`, `${now}B(p, ε) は V と交わらない`]
      return [
        `${p} は外点（${has}）。境界までの距離${which} ${d}（ε ≤ ${num(dist)} なら B(p, ε) は V と交わらない）`,
        now + (eps <= dist ? 'B(p, ε) は V と交わらない' : 'B(p, ε) は V の点も含む（ε が境界までの距離より大きい）'),
      ]
    default:
      return []
  }
}

/**
 * 行が集合の書き方か（PT0 の 3。⚙ を入れなくても開・閉の 1 行目を出す行）。内包的表記・有限集合 `\{…\}`、
 * 境界・閉包・内部・外部（`\partial`・`\overline`・`^{\circ}`・`\operatorname{bd}` など）、集合の演算（`\cup`・`\cap`・`\setminus`・補集合 `^c`）、
 * 所属 `\in`、集合の名前だけの行（`A`。2D の領域になったなら集合の名前）。ふつうの不等式の行（`y<x^2`）・論理の記号だけの行は違う
 */
export function isSetRow(latex: string): boolean {
  const s = latex.trim()
  if (/\\\{|\\lbrace|\\left\\\{/.test(s)) return true
  if (/\\overline|\\bar\{|\\circ\b|\\setminus|\\cup(?![a-zA-Z])|\\cap(?![a-zA-Z])|\\in(?![a-zA-Z])|\\notin(?![a-zA-Z])|\\triangle/.test(s)) return true
  if (/\\operatorname\{(bd|Bd|cl|Cl|int|Int|ext|Ext)\}/.test(s)) return true
  // 境界 ∂（偏微分 \frac{\partial …}{\partial x}・\partial_x は除く）
  if (/\\partial(?!\s*_)/.test(s) && !/\\frac\s*\{\s*\\partial/.test(s)) return true
  // 補集合 A^c・A^{c}
  if (/[A-Za-z}]\s*\^\s*(\{\s*)?c(?![a-zA-Z])/.test(s)) return true
  // 集合の名前だけ（A・A_1・\Omega）
  return /^(?:[A-Za-z]|\\[A-Za-z]+)(?:_\{?[A-Za-z0-9]+\}?)?$/.test(s)
}
