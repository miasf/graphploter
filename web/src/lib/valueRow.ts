// 図を描かず、数の値（か真偽）だけを出す行か（2026-12-23 利用者の報告）。
//
// 非表示の行は、重い図を作らないように計算しない。ところが定積分・和・極限・数の式のように値だけを出す行も飛ばしていたので、
// 初めから非表示の行（サンプル・保存したグラフ）は、一度表示するまで値も厳密値も出なかった。
// 値だけの行は、非表示でも計算する。ここは計算エンジンに送る前の文だけで見分ける（図を描く行を「値」と言うと、非表示の重い図を計算して
// しまうので、分からないものは「値でない」とする。「値でない」と言った行は、今までどおり表示したときに計算する）

/** 2D で塗らない定数の面 `z = 1` の種類の文 */
export const CONSTANT_KIND = /^\S+ = 定数（2D では塗らない）/

/**
 * 式の下に出す種類の文。数の値だけの行（測度・定積分・行列式 |Q| など）は「数の値」と書く。3D では、値の高さの平面を描くので、そう添える
 * （前は座標の無い `|Q|` も「z = f(x, y)」と出た）。`z=2` のように左辺のある行はそのまま。`valued` は、値が数 1 つに決まったか
 */
export function shownKind(kind: string, source: string, valued: boolean): string {
  if (!valued || /^\s*\w+\s*=/.test(source)) return kind
  return kind.replace(CONSTANT_KIND, '数の値').replace(/^z = f\(x, y\)/, '数の値（高さがこの値の平面）')
}

/** 値を作る演算子（これ以外の @… は、図・見方の行とみなす） */
const VALUE_OPS = new Set(['sum', 'prod', 'int', 'pvint', 'fpint', 'lim', 'seqlim', 'mlim', 'intset', 'sumset', 'prodset', 'max', 'min', 'sup', 'inf', 'at', 'logbase', 'mixed', 'norm', 'ind', 'res', 'diff', 'lebint', 'lowint', 'upint', 'det', 'jacobianof', 'indicator', 'cases'])
/** 変数が集合の中の点になる積分（∫_A f dλ など）。座標は全部、積分の中のもの */
const OVER_SETS = /@(intset|lebint)\(/
/** 図の座標・媒介変数になる名前 */
const COORDINATES = new Set(['x', 'y', 'z', 'w', 'r', 't', 'u', 'v', 'theta', 'phi', 'rho', 'θ', 'φ', 'ρ'])
/** 図・表を作る名前（`\operatorname{table}(…)` など） */
const PICTURES = /\{(frame|table|cells|voronoi|delaunay|hull|spectrum|mapping|descent|act|amoeba|coamoeba|dominant|termpolygon)\}/
/** 集合の個数・長さ（中の条件の文字は、その集合の中だけのもの） */
const SIZES = /(?:\{count\}|#|abs)\s*\(\s*⦃/
/** 真偽を答える関係（数から始まる行だけ。`a=3`・`f(1)=2` のように左が名前の行は、定義かもしれない） */
const COMPARISONS = '=<>≤≥≠∈∉'
const RELATIONS = '=<>≤≥≠≈∈∉∋⊂⊆⊊⊃⊇⊋⊄⊈⊅⊉∪∩∖△ᶜ∁∂∧∨¬⇒⇐⇔⊕⊙⊼⊽∼∣,;'

/** 名前の並び（`{alpha}`・英字の続き・1 文字）。関数の名前・演算子の名前は除く */
function names(text: string): string[] {
  const out: string[] = []
  for (const m of text.replace(/@[A-Za-z]+/g, ' ').matchAll(/\{(\w+)\}|[A-Za-zθφρ]+/g)) {
    if (m[1]) out.push(m[1])
    else if (COORDINATES.has(m[0])) out.push(m[0])
    // 続けて書いた文字の積（xy・cx）。3 文字以上は関数の名前のほうが多いので、x・y・z だけでできた並びに限る
    else if (m[0].length === 2 || /^[xyz]+$/.test(m[0])) out.push(...m[0])
  }
  return out
}

/** `sliders`: スライダーの名前（t や r がスライダーなら、座標でなく数） */
export function isValueText(text: string, sliders: ReadonlySet<string> = new Set()): boolean {
  let t = text.trim()
  const bound = new Set<string>()
  // ∀・∃ の文: 座標が残っていなければ、真か偽かの行
  const statement = /^(¬\s*)?@(forall|exists|unique)\(/.test(t)
  if (statement) {
    for (const m of t.matchAll(/@(?:forall|exists|unique)\(\(?([^∈()]*)/g)) for (const v of m[1].split(',')) bound.add(v.trim().replace(/[{}]/g, ''))
    t = t.replace(/@(forall|exists|unique)/g, '')
  }
  // 添字の共有の長さ w(Y)・w(D_{P,Q}(2))・Δ({P,Q,R})（core/src/views/shared_index.rs）。中は点とテンソルの名前だけなので、数 1 つ
  t = t
    .replace(/(^|[^\w@{}])w\s*\((?=\s*(?:[A-Z](?![\w(])|@ddir\(|D_\())/g, '$1@norm(')
    .replace(/@lap\s*\((?=\(*[A-Z])/g, '@norm(')
    .replace(/@ddir\(\([^()]*\)\)/g, ' ')
  if (t === '' || t.startsWith('⦃') || t.includes('"') || PICTURES.test(t)) return false
  if (SIZES.test(t)) t = t.replace(/⦃[^⦃⦄]*⦄/g, ' ')
  for (const m of t.matchAll(/@([A-Za-z]+)(?:\(\(?([^()]*))?/g)) {
    // 素数ごとの大きさ |x|_p は、値だけの行なら木の図。等式なら真偽だけ
    if (m[1] === 'padicabs' && t.includes('=')) continue
    if (!VALUE_OPS.has(m[1])) return false
    // 微分の変数は、束ねられずに残る
    if (m[1] === 'diff' || m[2] === undefined) continue
    // 条件の上の上限 @sup(x,y; 条件) は、; の前の名前の全部（文書 33 の TI4）
    if (/^(sup|inf|max|min)$/.test(m[1]) && /^[^;∈]*;/.test(m[2])) {
      for (const v of m[2].split(';')[0].split(',')) bound.add(v.trim().replace(/[{}]/g, ''))
      continue
    }
    for (const v of m[2].split(m[1] === 'mlim' ? ',' : /[,;∈].*$/s)) bound.add(v.trim().replace(/[{}]/g, ''))
  }
  if (!statement) {
    let depth = 0
    for (const [k, c] of [...t].entries()) {
      if ('([{⦃⟦⟨'.includes(c)) depth++
      else if (')]}⦄⟧⟩'.includes(c)) depth--
      else if (depth === 0 && RELATIONS.includes(c)) {
        const left = [...t].slice(0, k).join('')
        if (!COMPARISONS.includes(c) || !(left.startsWith('@') || (/\d/.test(left) && !/[A-Za-z]/.test(left)))) return false
        break
      }
    }
    // 点・ベクトル・リスト（コンマの入った、全体をくくる括弧）は図になる
    if (/^[([].*[)\]]$/s.test(t) && splitsInside(t)) return false
  }
  if (OVER_SETS.test(t)) return true
  // 測度 λ({x ∣ …}) の集合の中の文字は、その集合の中だけのもの
  return !names(t.replace(/⦃[^⦃⦄]*⦄/g, ' ')).some((n) => COORDINATES.has(n) && !bound.has(n) && !sliders.has(n))
}

/** 全体をくくる括弧 1 組の中に、コンマがあるか */
function splitsInside(t: string): boolean {
  let depth = 0
  let comma = false
  for (let i = 0; i < t.length; i++) {
    if ('([{⦃'.includes(t[i])) depth++
    else if (')]}⦄'.includes(t[i])) {
      depth--
      if (depth === 0 && i < t.length - 1) return false
    } else if (depth === 1 && t[i] === ',') comma = true
  }
  return comma
}
