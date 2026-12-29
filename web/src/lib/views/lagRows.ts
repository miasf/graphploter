// 遅れの積の行 y_t=\sum_i h_i x_{t-i}+\cdots（core/src/views/histories/lags.rs）と、座標・媒介変数と同じ字の入力の並び x=[1,2,3,4]。
// 並びの名前が座標の字のときは、ほかの行の定義にならない（x は座標のまま）ので、遅れの積の行がある間だけ、その行を別に渡す。
// 名前がほかの字の並び U=[…] は、今までどおり定義の行として届く

/** 名前で定義にならない字（core/src/textbook/iterated.rs の past と同じ） */
const COORDINATE = 'xyzwrstuv'

const LAGGED = /^\s*([A-Za-z]|\{\w+\})_\(([a-z])\)\s*=(?=.*@sum)(.*)$/s
const LIST = new RegExp(String.raw`^\s*([${COORDINATE}])\s*=\s*\[[^;:]*\]\s*$`, 's')

export interface LagRows {
  /** 出力の名前（y） */
  outputs: Set<string>
  /** 入力の、座標と同じ字の名前（x） */
  inputs: Set<string>
}

/** 式の一覧（計算エンジンの文）の、遅れの積の出力と入力の名前 */
export function lagRows(texts: readonly (string | null)[]): LagRows {
  const out: LagRows = { outputs: new Set(), inputs: new Set() }
  for (const t of texts) {
    const m = t === null || !t.includes('@sum') ? null : LAGGED.exec(t)
    if (!m) continue
    const used = [...m[3].matchAll(new RegExp(String.raw`(?<![A-Za-z}])([${COORDINATE}])_\(${m[2]}-`, 'g'))].map((u) => u[1])
    if (used.length === 0) continue
    out.outputs.add(m[1])
    used.forEach((u) => out.inputs.add(u))
  }
  return out
}

/** 遅れの積の入力に使われている並びの行か */
export function isLagInput(text: string | null, rows: LagRows): boolean {
  const m = text === null || rows.inputs.size === 0 ? null : LIST.exec(text)
  return m !== null && rows.inputs.has(m[1])
}

/** 入力の並びが変わったら計算し直す行か: 遅れの積の行と、その出力を使う行 */
export function readsLag(text: string | null, rows: LagRows): boolean {
  return text !== null && [...rows.outputs].some((y) => text.includes(`${y}_`))
}
