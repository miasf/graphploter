// 数式入力欄（MathLive）の共通設定: フォントの場所、自動変換の一覧、画面上の数式キーボード。

import { MathfieldElement, type VirtualKeyboardKeycap } from 'mathlive'
import { coordName, latexName, prettyName } from './params'
import { COMMON_SYMBOLS, SYMBOL_PAGES, type SymbolKey } from './keyboardSymbols'
import { CALC_PAGES, CALC_VIEW_PAGES, EXTERIOR_KEYS, FUNCTION_TAB_PAGES, LINEAR_KEYS, LIMIT_TEMPLATE, MATRIX_ROWS, MATRIX_VIEW_PAGES, NEWTON, SPECIAL_PAGES, fn, quickFunctions } from './calcKeys'
import { FUNCTION_SHORTCUTS } from './autoNames'
import { placeTip, shortTip } from './keyTip.ts'

// フォントは public/mathlive-fonts に置いてある（npm run fonts でコピーされる）
// 相対パスだとスクリプトの場所が基準になってしまうので、ページの URL を基準にした絶対 URL にする
MathfieldElement.fontsDirectory = new URL(`${import.meta.env.BASE_URL}mathlive-fonts`, document.baseURI).href
MathfieldElement.soundsDirectory = null // キーを押したときの音を鳴らさない

// 計算側で使える記法を、MathLive の同じ表示に対応付ける。
export const FIELD_MACROS = {
  thinspace: '\\,',
  medspace: '\\:',
  thickspace: '\\;',
  negthinspace: '\\!',
  substack: '\\begin{gathered}#1\\end{gathered}',
  // MathLive は \dots を知らない（赤い字になる）。計算エンジンへの文（latex.ts）は、もとから \ldots と同じに読む
  dots: '\\ldots',
}

/**
 * 入力中の自動変換。例: "pi" と打つと π、"sqrt" と打つと √ になる。
 * MathLive の標準の変換表は、"in" が ∈ になるなどこのアプリに合わないので、必要なものだけにしている。
 * 関数名（sin・floor・nCr・besselJ など）は立体の関数名になる（長い名前を優先するので、sinc が「\\sin c」にはならない）。
 * スマホの文字入力でも効くよう、入力欄（MathInput.svelte）でも同じ表で置き換える（autoNames.ts）。
 */
export const SHORTCUTS: Record<string, string> = {
  pi: '\\pi',
  // 座標の名前（座標系。計画 S38）
  theta: '\\theta',
  phi: '\\varphi',
  rho: '\\rho',
  sigma: '\\sigma',
  tau: '\\tau',
  '<=': '\\le',
  '>=': '\\ge',
  // キーボードの * は掛け算の点（·）にする（利用者の指定。2026-12-04）。上付きの x^* は共役のまま読む（latex.ts）
  '*': '\\cdot',
  // 数学の記法（計画 docs/plan-math-notation.md）。"int" は e^{int}（フーリエ級数）を壊すので変換しない（∑∫∈ のタブから入れる）
  '!=': '\\ne',
  '=>': '\\Rightarrow',
  sum: '\\sum_{n=1}^{#?}',
  prod: '\\prod_{n=1}^{#?}',
  lim: LIMIT_TEMPLATE,
  nabla: '\\nabla',
  xor: '\\oplus',
  infty: '\\infty',
  sqrt: '\\sqrt{#?}',
  gamma: '\\Gamma',
  // 関数名（floor・erf・besselJ なども。打つと立体の関数名になる。autoNames.ts）
  ...FUNCTION_SHORTCUTS,
}

/**
 * 中身（.ML__content）は横に送るために、はみ出しを隠す。指数の中の根号などは MathLive の箱の計算より 2px ほど上にはみ出し、
 * 横棒や根号の上が切れる（z^2e^{-\sqrt{x^2+y^2+z^2}}。2026-12-09）。外の箱（.ML__container）の余白 4px に、
 * 中身の箱を上下へ広げる（負の margin と同じだけの padding なので、欄の高さと式の位置は変わらない）。
 *
 * 独立した上付きだけを読みやすく拡大する。MathLive は下付きがあると、
 * 基準線より下の余白を含む ML__vlist-t2 を作る。その場合は計算済みの添字の寸法を使う。
 */
export const MATH_DISPLAY_SHEET = new CSSStyleSheet()
MATH_DISPLAY_SHEET.replaceSync(`
  .ML__msubsup > .ML__vlist-t:not(.ML__vlist-t2) > .ML__vlist-r > .ML__vlist > span > span[style*="font-size: 70%"] { font-size: 86% !important; }
  .ML__msubsup > .ML__vlist-t:not(.ML__vlist-t2) > .ML__vlist-r > .ML__vlist > span > span[style*="font-size: 50%"] { font-size: 72% !important; }
  .ML__op-symbol.ML__large-op { font-family: KaTeX_Size2, "Graphploter Closed Integral Display" !important; }
  .ML__op-symbol.ML__small-op { font-family: KaTeX_Size1, "Graphploter Closed Integral Inline" !important; }
  .ML__container > .ML__content { margin-top: -4px; margin-bottom: -4px; padding-top: 6px; padding-bottom: 6px; }
`)

// 雛形を埋めるためにタブを離れずに済むよう、同じ段に文字・数・演算を置く。
function argumentKeys(names = 'xyzt'): KeyboardRow {
  return [
    ...[...names].map(c => ({
      latex: c, tooltip: c + '（長押しで添字・2乗・べき乗）',
      variants: [c + '_{#?}', c + '^{2}', c + '^{#?}', ...(c === 'f' ? ['t', 'N', 'g'] : [])],
    })),
    { latex: '0', tooltip: '0（長押しで小数点・π・∞）', variants: ['.', '\\pi', '\\infty'] },
    { latex: '1', tooltip: '1（長押しで 2〜9）', variants: [...'23456789'] },
    { latex: '+', tooltip: '足し算（長押しで引き算・掛け算・分数・等号・ウェッジ積と「かつ」∧・または ∨）', variants: ['-', '\\cdot', '\\frac{#@}{#?}', '=', '\\wedge', '\\lor'] },
    { latex: ',', tooltip: 'カンマ（長押しで括弧）', variants: ['(', ')', '[', ']'] },
  ]
}

// どのタブも右下の4つを同じ順序・位置にする。
const editKeys = (): Partial<VirtualKeyboardKeycap>[] =>
  ['[left]', '[right]', '[hide-keyboard]', '[backspace]'].map(label => ({ label, width: 1 }))

const nextSlot: Partial<VirtualKeyboardKeycap> = {
  label: '⇥', class: 'action next-slot', command: 'moveToNextPlaceholder', tooltip: '次の空欄へ',
}

// 演算のキー。論理の記号は、同じ働きの演算の長押しに置く: かつ ∧ は積（ベクトルや形式どうしなら外積）、または ∨ と排他的論理和 ⊕ は和、
// でない ¬ はマイナス、ならば ⇒ と同値 ⇔ は等号の仲間（2026-12-25 に利用者の希望）
const TIMES_KEY = {
  latex: '\\cdot', label: '×', tooltip: '掛け算（長押しで、外積・集合の直積 ×・ウェッジ積と「かつ」∧・テンソル積 ⊗・畳み込み ∗）',
  variants: ['\\times', '\\wedge', '\\otimes', { latex: '\\ast', label: '∗' }],
}
const PLUS_KEY = { latex: '+', tooltip: '足し算（長押しで、±・または ∨・排他的論理和と直和 ⊕）', variants: ['\\pm', '\\lor', '\\oplus'] }
const MINUS_KEY = { latex: '-', tooltip: '引き算・マイナス（長押しで、でない ¬・差集合 ∖）', variants: ['\\neg', '\\setminus'] }
const RELATIONS = ['<', '>', '\\le', '\\ge', '\\ne', '\\in', '\\Rightarrow', '\\Leftrightarrow']
const RELATIONS_JA = '< > ≤ ≥ ≠ ∈ と、ならば ⇒・同値 ⇔'

// ページ名から目次を開く。ページ送り・編集キーは目次でも同じ位置に置く。
function pagedLayout(prefix: string, label: string, pages: { title: string; rows: KeyboardRow[]; arguments?: KeyboardRow }[]): KeyboardLayout {
  const n = pages.length
  const id = (k: number) => prefix + '-' + (k + n) % n
  const index = prefix + '-index'
  const jump = (label: string, to: string, tooltip: string, width: 1 | 2 | 5 = 1): Partial<VirtualKeyboardKeycap> => ({
    label, width, class: width === 1 ? 'action' : 'action small', command: ['switchKeyboardLayer', to], tooltip,
  })
  const nav = (k: number | null): KeyboardRow => [
    jump('◀', id((k ?? 0) - 1), '前のページ'),
    jump(k === null ? '目次' : pages[k].title + ' ▾', k === null ? id(0) : index,
      k === null ? '最初のページ' : pages[k].title + '（' + (k + 1) + '/' + n + '）・目次を開く', 2),
    jump('▶', id(k === null ? 0 : k + 1), '次のページ'),
    nextSlot, ...editKeys(),
  ]
  const layers = pages.map((page, k) => {
    const rows = [...page.rows]
    // 空いている段に、雛形の引数を埋めるキーを置く。
    if (rows.length < 3) rows.push(['2', '3', '4', '5', '6', '7', '8', '9'])
    if (rows.length < 4) rows.push(page.arguments ?? argumentKeys())
    return { id: id(k), rows: [...rows, nav(k)] }
  })
  // 目次は 4 段まで（段が増えるとキーボードの高さが変わる）: 8 頁までは 1 段 2 つ、それより多ければ 4 つ
  const perRow = n <= 8 ? 2 : 4
  const contents: KeyboardRow[] = []
  pages.forEach((page, k) => {
    if (k % perRow === 0) contents.push([])
    contents[contents.length - 1].push(jump(page.title, id(k), page.title, perRow === 2 ? 5 : 2))
  })
  layers.push({ id: index, rows: [...contents, nav(null)] })
  return { label, tooltip: label + '（ページ名を押すと目次）', layers }
}

const SPECIAL_LAYOUT = pagedLayout('special', '特殊', SPECIAL_PAGES.map(({ title, keys }) => {
  const rows: KeyboardRow[] = []
  for (let r = 0; r < keys.length; r += 5) rows.push(keys.slice(r, r + 5))
  return { title, rows }
}))
const CALC_LAYOUT = pagedLayout('calc', '∑∫∈', [...CALC_PAGES, ...CALC_VIEW_PAGES])
const MATRIX_TITLES = ['雛形', '演算', 'ベクトル', '作図']
const matrixPages = MATRIX_ROWS.map((keys, k) => {
  const split = Math.ceil(keys.length / 2)
  const args = k === 0
    ? ['0', '1', '-', '.', 'x', 'y', 'z', ',']
    : argumentKeys(k === 3 ? 'ABCP' : 'ABxy')
  return { title: MATRIX_TITLES[k], rows: [keys.slice(0, split), keys.slice(split)], arguments: args }
})
const MATRIX_LAYOUT = pagedLayout('matrix', '行列', [
  ...matrixPages, { title: '線形代数', rows: LINEAR_KEYS, arguments: argumentKeys('ABuv') },
  { title: '外積代数', rows: EXTERIOR_KEYS, arguments: argumentKeys('ABuv') },
  ...MATRIX_VIEW_PAGES.map((p) => ({ ...p, arguments: argumentKeys('ABuv') })),
])

/** abc タブのキー（keyboardSymbols.ts の書き方 → MathLive のキー） */
function symbolKey(k: SymbolKey): Partial<VirtualKeyboardKeycap> {
  if (typeof k === 'string') {
    if (!/^[a-z]$/i.test(k)) return { latex: k, tooltip: k }
    const other = k === k.toLowerCase() ? k.toUpperCase() : k.toLowerCase()
    return { latex: k, tooltip: k + '（長押しで ' + other + '・添字・ベクトル）',
      variants: [other, k + '_{#?}', '\\vec{' + k + '}'] }
  }
  const length = k.label ? [...k.label].length : 0
  const longArrow = /^\\[Ll]ong/.test(k.latex) || k.latex === '\\biconditional'
  const wideArrow = k.latex === '\\iff' || k.latex === '\\Longleftrightarrow'
  return {
    ...k,
    ...(length > 2 || longArrow ? { class: 'small' } : {}),
    ...(length >= 4 || k.label === '∇×' || wideArrow ? { width: 2 as const } : {}),
  }
}

/**
 * abc タブ: 文字と、LaTeX で書ける数学記号（keyboardSymbols.ts）。ページごとに層を分け、下の段の ◀ ▶ でめくる。
 * 真ん中のページ名を押すと目次（分類の一覧）が出て、分類の最初のページへ飛べる
 */
const ABC_LAYOUT = (() => {
  const n = SYMBOL_PAGES.length
  const id = (j: number) => `abc-${(j + n) % n}`
  const subscript = { label: 'x₂', latex: '#@_{#?}', tooltip: '添字（直前の文字に付ける）' }
  // ページ名は名前と番号の 2 段。幅 360px では「順序・論理の関係 16/27」が 1 行に収まらず両端が切れていた（文書 21 の区切りのデバッグ）
  const nav = (k: number, title: string): Partial<VirtualKeyboardKeycap>[] => [
    { label: '◀', class: 'action', width: 1, command: ['switchKeyboardLayer', id(k - 1)], tooltip: '前のページ' },
    {
      // 名前は「・」「（」と空白の所でだけ折る（app.css の keep-all。「順序・論理の関係」が「順序・論理の関 / 係」と切れないように）
      label: `<span class="page-title">${title.replaceAll('・', '・<wbr>').replaceAll('（', '<wbr>（')}</span><span class="page-count">${k + 1}/${n}</span>`,
      class: 'action small page-name', width: 5, command: ['switchKeyboardLayer', 'abc-index'], tooltip: `${title}（${k + 1}/${n}）・目次（分類の一覧）`,
    },
    { label: '▶', class: 'action', width: 1, command: ['switchKeyboardLayer', id(k + 1)], tooltip: '次のページ' },
    subscript,
    ...editKeys(),
  ]
  const pages = SYMBOL_PAGES.map((page, k) => {
    let rows: Partial<VirtualKeyboardKeycap>[][]
    if (page.rows) {
      rows = page.rows.map((r) => r.map(symbolKey))
      if (page.section === 'abc') {
        rows[2].unshift({ label: k === 0 ? 'ABC' : 'abc', class: 'action small', command: ['switchKeyboardLayer', id(1 - k)] })
        rows[3] = [
          { latex: '(', variants: ['[', '\\{'] }, { latex: ')', variants: [']', '\\}'] },
          { latex: ',' }, { latex: '=', variants: RELATIONS },
          { latex: '0', variants: ['.', '\\pi', '\\infty'] }, { latex: '1', variants: [...'23456789'] },
          { latex: '+', variants: ['\\pm', '\\cdot', '\\frac{#@}{#?}', '\\wedge', '\\lor', '\\oplus'] }, MINUS_KEY,
        ]
      }
    } else {
      rows = []
      const keys = page.keys ?? []
      for (let r = 0; r < keys.length; r += 10) rows.push(keys.slice(r, r + 10).map(symbolKey))
    }
    while (rows.length < 4) rows.push([]) // ページによって高さが変わらないように
    rows.push(nav(k, page.title))
    return { id: id(k), rows }
  })
  // 目次: 分類ごとに、最初のページへ飛ぶボタン
  const sections: Partial<VirtualKeyboardKeycap>[] = []
  SYMBOL_PAGES.forEach((page, k) => {
    if (k > 0 && SYMBOL_PAGES[k - 1].section === page.section) return
    const count = SYMBOL_PAGES.filter((p) => p.section === page.section).length
    sections.push({
      label: page.section,
      class: 'action small',
      width: 2,
      command: ['switchKeyboardLayer', id(k)],
      tooltip: `${page.section}（${count} ページ）`,
    })
  })
  const index: Partial<VirtualKeyboardKeycap>[][] = []
  for (let r = 0; r < sections.length; r += 5) index.push(sections.slice(r, r + 5))
  while (index.length < 4) index.push([])
  index.push([
    { label: '目次', class: 'action small', width: 5, command: ['switchKeyboardLayer', id(0)], tooltip: '最初のページ' },
    { label: '[return]', width: 1 }, subscript,
    ...editKeys(),
  ])
  return {
    label: 'abc',
    tooltip: '文字と記号（◀ ▶ でページをめくる。真ん中を押すと目次）',
    layers: [...pages, { id: 'abc-index', rows: index }],
  }
})()

// ---- タブを切り替えて戻ったとき、最後に開いていたページを出す ----
// MathLive はタブを押すと、そのタブの最初のページ（層）を出す。ページのあるタブ（abc・特殊）は、
// タブを押した瞬間に行き先を「そのタブで最後に開いていたページ」に書き換える

/** ページのあるタブの層の id（abc-3、special-0 など） */
const PAGED_LAYER = /^(abc|special|calc|matrix|func)-/
/** タブ → 最後に開いていたページの層の id */
const lastPage = new Map<string, string>()

function setupPageMemory() {
  document.addEventListener(
    'pointerdown',
    (e) => {
      const target = e.target instanceof Element ? e.target : null
      if (!target?.closest('.ML__keyboard')) return
      // 今出ているページを覚える（このタブから出ていく前に）
      const shown = document.querySelector('.ML__keyboard .MLK__layer.is-visible')?.id ?? ''
      const m = PAGED_LAYER.exec(shown)
      if (m && !shown.endsWith('-index')) lastPage.set(m[1], shown)
      // 押したのがタブなら、行き先を最後に開いていたページにする
      const tab = target.closest('[data-layer]')
      const to = tab?.getAttribute('data-layer') ?? ''
      const t = PAGED_LAYER.exec(to)
      const saved = t ? lastPage.get(t[1]) : undefined
      if (tab && saved && saved !== to && t![1] !== m?.[1]) tab.setAttribute('data-layer', saved)
    },
    true,
  )
}

// ---- タブの移動やキーボードを閉じる操作が、裏の画面に届かないようにする ----
// MathLive はタブに指が触れた瞬間（pointerdown）に層を切り替える。行き先の層の段が少ないとキーボードが
// その場で縮むので、指を離したときの pointerup・click は、指の下に出てきた式の一覧のボタンに届いてしまう。
// タブを押してから指を離すまで（と、そのあとの click まで）は、キーボードの外に届く操作を捨てる。

/** タブを押してからの操作を捨てる時間の上限（指を離してから click が来るまでの猶予） */
const TAB_GUARD_MS = 600

function setupTabTapGuard() {
  const host = () => document.getElementById('math-keyboard')
  let pointerId: number | null = null
  let until = 0
  const active = () => pointerId !== null || performance.now() < until
  const outside = (t: EventTarget | null) => !(t instanceof Node && t.isConnected && host()?.contains(t))

  document.addEventListener(
    'pointerdown',
    (e) => {
      const target = e.target instanceof Element ? e.target : null
      // 新しいタップは直前の click 待ちから除外する。
      until = 0
      if (!target?.closest('.ML__keyboard [data-layer]') &&
          keyIcon(target?.closest('.MLK__row > div')) !== '#svg-keyboard-down') return
      pointerId = e.pointerId
    },
    true,
  )
  const swallow = (e: Event) => {
    if (!active() || !outside(e.target)) return
    e.preventDefault()
    e.stopImmediatePropagation()
  }
  const release = (e: PointerEvent) => {
    if (pointerId !== e.pointerId) return
    swallow(e)
    pointerId = null
    until = performance.now() + TAB_GUARD_MS
  }
  document.addEventListener('pointerup', release, true)
  document.addEventListener('pointercancel', release, true)
  for (const type of ['mousedown', 'mouseup', 'touchend', 'click', 'dblclick', 'contextmenu'])
    document.addEventListener(type, (e) => {
      swallow(e)
      if (e.type === 'click') until = 0 // click が来たら、それで終わり
    }, true)
}

// ---- キーの名前の表示 ----
// PC: カーソルを少し当てていると名前が出る。スマホ: 長押しで名前が出る（名前が出てから指を離したときは、
// そのキーを入力しない）。名前はキーの tooltip（MathLive が data-tooltip に入れる）。
// MathLive 自身の吹き出しは、スマホではキーの外が切り取られて見えないので、ページの一番上に別の吹き出しを出す。

/** 絵だけのキー（MathLive が用意しているもの）の名前。絵の id → 名前 */
const ICON_NAMES: Record<string, string> = {
  '#svg-delete-backward': '一文字消す',
  '#svg-arrow-left': 'カーソルを左へ',
  '#svg-arrow-right': 'カーソルを右へ',
  '#svg-commit': '改行（下に新しい式を足す）',
  '#svg-keyboard-down': 'キーボードを閉じる',
  '#svg-shift': 'シフト（大文字）',
}

function keyIcon(key?: Element | null) {
  const use = key?.querySelector('use')
  return use?.getAttribute('xlink:href') ?? use?.getAttribute('href')
}

/** キーボードの中のキーと、その名前 */
function keyAt(target: EventTarget | null): { key: HTMLElement; name: string } | null {
  const key = target instanceof Element ? target.closest<HTMLElement>('.MLK__row > *') : null
  if (!key || !key.closest('.ML__keyboard')) return null
  let name = key.dataset.tooltip
  if (!name) {
    // 絵だけのキーには名前が付いていないので、絵の種類から決める
    const icon = keyIcon(key)
    name = icon ? ICON_NAMES[icon] : undefined
  }
  return name ? { key, name } : null
}

/** 長押しで出る、別の候補の欄（出ていなければ null） */
function variantPanel(): HTMLElement | null {
  return document.querySelector<HTMLElement>('.MLK__variant-panel.is-visible')
}

/** カーソルを当ててから、名前を出すまでの時間（ミリ秒） */
const HOVER_MS = 600
/** 長押しとみなすまでの時間（ミリ秒） */
const LONG_PRESS_MS = 450

function setupKeyTips() {
  const bubble = document.createElement('div')
  bubble.className = 'key-tip'
  bubble.setAttribute('role', 'tooltip')
  bubble.hidden = true
  document.body.append(bubble)

  /**
   * キーの上に名前を出す（画面からはみ出さないように左右を寄せる）。長押しで別の候補（MathLive の候補の欄）が出ているときは、
   * 候補に重ならない所にだけ出す: 全部の文が置けなければ短い文で、それも置けなければ出さない（keyTip.ts）
   */
  function show(key: HTMLElement, name: string) {
    bubble.hidden = false
    const panel = variantPanel()?.getBoundingClientRect() ?? null
    const view = { width: window.innerWidth, height: window.innerHeight }
    for (const text of panel ? [name, shortTip(name)] : [name]) {
      bubble.textContent = text
      bubble.style.left = bubble.style.top = '0'
      const at = placeTip(bubble.offsetWidth, bubble.offsetHeight, key.getBoundingClientRect(), panel, view)
      if (!at) continue
      bubble.style.left = `${at.left}px`
      bubble.style.top = `${at.top}px`
      return
    }
    bubble.hidden = true
  }
  const hide = () => {
    bubble.hidden = true
  }

  let timer: ReturnType<typeof setTimeout> | undefined

  // PC: カーソルを当てる
  let hovered: HTMLElement | null = null
  document.addEventListener('pointerover', (e) => {
    if (e.pointerType !== 'mouse') return
    const hit = keyAt(e.target)
    if (hit?.key === hovered) return
    clearTimeout(timer)
    hide()
    hovered = hit?.key ?? null
    if (hit) timer = setTimeout(() => show(hit.key, hit.name), HOVER_MS)
  })
  document.addEventListener('pointerdown', (e) => {
    if (e.pointerType === 'mouse') {
      clearTimeout(timer) // 押したら出さない
      hide()
    }
  })

  // スマホ: 長押し
  let start: { x: number; y: number } | null = null
  let shown = false
  document.addEventListener(
    'pointerdown',
    (e) => {
      if (e.pointerType === 'mouse') return
      clearTimeout(timer)
      hide()
      shown = false
      const hit = keyAt(e.target)
      start = hit ? { x: e.clientX, y: e.clientY } : null
      if (hit) {
        timer = setTimeout(() => {
          shown = true
          show(hit.key, hit.name)
        }, LONG_PRESS_MS)
      }
    },
    true,
  )
  document.addEventListener(
    'pointermove',
    (e) => {
      if (e.pointerType === 'mouse' || !start || shown) return
      if (Math.hypot(e.clientX - start.x, e.clientY - start.y) > 10) {
        clearTimeout(timer)
        start = null
      }
    },
    true,
  )
  // 候補の欄が出ている間: 指でなぞった候補を明るくする（指を離すと、その候補を MathLive が入力する）
  document.addEventListener(
    'pointermove',
    (e) => {
      if (e.pointerType === 'mouse') return
      const panel = variantPanel()
      if (!panel) return
      const under = document.elementFromPoint(e.clientX, e.clientY)?.closest('.MLK__variant-panel .item')
      panel.querySelectorAll('.item').forEach((it) => it.classList.toggle('is-active', it === under))
    },
    true,
  )
  const release = (e: PointerEvent) => {
    const panel = variantPanel()
    // 候補から元のキーへ戻ると MathLive の pointerenter で再び押下状態になる。
    // そのまま離しても通常のキーを誤入力しないようにし、候補の確定と後始末は通す。
    if (panel && e.target instanceof Element) {
      e.target.closest('.MLK__row > .is-pressed')?.classList.remove('is-pressed')
    }
    if (e.pointerType === 'mouse') return
    clearTimeout(timer)
    start = null
    // 候補の欄が出ている（別の候補のあるキーの長押し）: 指を離した所の候補を入力する。候補の外で離したら何も入れない
    if (panel) {
      const under = document.elementFromPoint(e.clientX, e.clientY)?.closest('.MLK__variant-panel .item')
      if (e.type === 'pointerup' && under && e.target !== under && !under.contains(e.target as Node)) {
        // 指の下の候補に、指を離したことを知らせる（押した所のキーに離した知らせが届く端末のため）
        under.dispatchEvent(new PointerEvent('pointerup', { bubbles: true, cancelable: true, pointerType: e.pointerType, pointerId: e.pointerId }))
      }
      shown = false
      hide()
      return
    }
    if (!shown) return
    shown = false
    hide()
    // 名前を見るための長押しなので、キーは入力しない（MathLive に指を離したことを知らせない）
    e.stopPropagation()
    e.preventDefault()
    // 押した見た目だけ元に戻す
    document.querySelectorAll('.ML__keyboard .is-pressed').forEach((k) => k.classList.remove('is-pressed'))
  }
  document.addEventListener('pointerup', release, true)
  document.addEventListener('pointercancel', release, true)
}

/** 「変数」のタブに並べる媒介変数 t₁, t₂, … の数 */
const NUMBERED_PARAMS = 8

/**
 * 「変数」のタブ: 今の次元で使える座標（x, y, z, w, w₂, …）と、媒介変数（t, u, v, t₁, t₂, …）を並べる。
 * 4次元目以降の座標の名前（w の次は w₂）を覚えていなくても、ここから入れられる
 */
function variablesLayout(dims: number) {
  const ordinal = (k: number) => `${k + 1}次元目の座標`
  const coords = Array.from({ length: dims }, (_, k) => {
    const name = coordName(k)
    return { latex: latexName(name), tooltip: `${ordinal(k)} ${prettyName(name)}${k === 3 ? '（w₁ と書いても同じ）' : ''}` }
  })
  const numbered = Array.from({ length: NUMBERED_PARAMS }, (_, k) => ({
    latex: `t_{${k + 1}}`,
    tooltip: `媒介変数 t${prettyName(String(k + 1))}（いくつでも使える。4つ以上なら多変数の図形）`,
  }))
  const rows: (string | Partial<VirtualKeyboardKeycap>)[][] = [
      [...coords, ...['b', 'c', 'r', 'n', '\\theta'].slice(0, Math.max(0, 8 - dims))],
      [
        { latex: 't', tooltip: '媒介変数 t（長押しで t₁〜t₈）', variants: numbered },
        { latex: 'u', tooltip: '媒介変数 u（曲面）' },
        { latex: 'v', tooltip: '媒介変数 v（曲面）' },
        ...numbered.slice(0, 5),
      ],
      [
        { latex: '(', tooltip: '左かっこ（長押しで { } [ ] ⟨ ⟩）', variants: [
            { latex: '\\left\\{#0\\right\\}', label: '{ }' },
            { latex: '\\left[#0\\right]', label: '[ ]' },
            { latex: '\\left\\langle#0\\right\\rangle', label: '⟨ ⟩' },
            { latex: '\\left\\{#0\\mid#?\\right\\}', label: '{ | }' },
          ] },
        { latex: ')', tooltip: '右かっこ（長押しで } ]）', variants: [{ latex: '\\}', label: '}' }, { latex: ']', label: ']' }] },
        { latex: ',', tooltip: 'カンマ（成分の区切り）' },
        { latex: '=', tooltip: '等号。長押しで ' + RELATIONS_JA, variants: RELATIONS },
        { latex: '#@_{#?}', label: 'x₂', tooltip: '添字（文字の後ろに数字を打っても添字になる）' },
        { latex: '\\left[#0\\right]', label: '[ ]', tooltip: 'リスト（[−1, 1] など）' },
        { label: 'x²', latex: '#@^{2}', variants: ['#@^{#?}', '#@^{3}'] },
        { label: '√', latex: '\\sqrt{#0}', variants: ['\\sqrt[3]{#0}'] },
      ],
      [...quickFunctions(), { latex: '0', variants: ['.', '\\pi', '\\infty'] },
        { latex: '1', variants: [...'23456789'] }, { latex: '2' },
        { latex: 'a', tooltip: 'パラメータ a（長押しで b・c・r・n）', variants: ['b', 'c', 'r', 'n'] }],
      [
        PLUS_KEY,
        MINUS_KEY,
        TIMES_KEY,
        { label: '[return]', width: 1 }, ...editKeys(),
      ],
  ]
  return { label: '変数', tooltip: '座標と媒介変数', rows }
}

/** キーボードの「変数」のタブに並べている座標の数（次元） */
let keyboardDims = 0
const compactNumeric = window.matchMedia('(max-width: 560px)')

/** 次元が変わったとき: 「変数」のタブの座標のキーを、その次元のものにする */
export function setKeyboardDims(dims: number) {
  if (dims === keyboardDims) return
  keyboardDims = dims
  window.mathVirtualKeyboard.layouts = keyboardLayouts(dims)
}

/** 候補の窓の、画面の端との隙間と、内側の余白（左右の合計） */
const PANEL_GAP = 8
const PANEL_PADDING = 12

/**
 * 長押しの候補の窓（MathLive は、どの候補も同じ大きさの箱に入れる）: 長い雛形の候補があるときは、箱を中身の長さに合わせ、
 * 窓を広げて、押したキー `anchor` の上に置き直す。どの候補も箱に入るなら、今までどおりの升目のまま
 */
function layoutVariants(panel: HTMLElement, anchor: HTMLElement | null) {
  const items = [...panel.querySelectorAll<HTMLElement>('.item')]
  for (const item of items) for (const name of ['width', 'height', 'flex-grow']) item.style.removeProperty(name)
  const range = document.createRange()
  const sizes = items.map(item => {
    range.selectNodeContents(item)
    const content = range.getBoundingClientRect()
    return { width: content.width + 5, height: content.height + 3, box: item.offsetWidth }
  })
  if (sizes.every((s, i) => s.width <= s.box && s.height <= items[i].offsetHeight)) return
  const at = (anchor ?? panel).getBoundingClientRect()
  const limit = window.innerWidth - 2 * PANEL_GAP
  const widths = sizes.map(s => Math.min(Math.max(s.box, Math.ceil(s.width) + 13), limit - PANEL_PADDING))
  const rowHeight = Math.max(items[0].offsetHeight, ...sizes.map(s => Math.ceil(s.height) + 5))
  // 段の数は、隣の候補と並べてできる数（窓は行の折り返し）
  const rows = (width: number) => {
    let [count, used] = [1, 0]
    for (const w of widths) {
      if (used + w > width) [count, used] = [count + 1, 0]
      used += w
    }
    return count
  }
  // いちばん長い候補の幅から始めて、キーの上の場所に収まり、縦長にならない幅まで広げる
  const room = Math.floor((at.top - PANEL_GAP - PANEL_PADDING) / rowHeight)
  let width = Math.max(...widths)
  while (width < limit - PANEL_PADDING && (rows(width) > room || rows(width) * rowHeight > width)) width = Math.min(width + 20, limit - PANEL_PADDING)
  items.forEach((item, i) => {
    item.style.width = `${widths[i]}px`
    item.style.height = `${rowHeight}px`
    item.style.flexGrow = '1'
  })
  panel.style.maxWidth = 'none'
  panel.style.height = 'auto'
  panel.style.width = `${width}px`
  const { offsetWidth: w, offsetHeight: h } = panel
  const clamp = (v: number, max: number) => Math.min(Math.max(v, PANEL_GAP), Math.max(max, PANEL_GAP))
  const above = at.top - h + 5
  let left = (at.left + at.right - w) / 2
  // 上に場所が無い（背の低い画面）: 押している指の下に候補が来ないように、キーの右か左へ
  if (above < 0) left = window.innerWidth - at.right >= at.left ? at.right + 4 : at.left - w - 4
  panel.style.left = `${clamp(left, window.innerWidth - w - PANEL_GAP)}px`
  panel.style.top = `${clamp(above, window.innerHeight - h - PANEL_GAP)}px`
}

// 文字だけを縮める。キーの大きさや長押し中の当たり判定は変えない（長押しの候補の窓は、箱のほうを中身に合わせる）。
function setupLabelFit(host: HTMLElement) {
  let pressed: HTMLElement | null = null
  host.addEventListener('pointerdown', (e) => {
    const key = e.target instanceof Element ? e.target.closest<HTMLElement>('.MLK__row > div') : null
    if (key) pressed = key
  }, true)
  function fit() {
    const keys = host.querySelectorAll<HTMLElement>(
      '.MLK__layer.is-visible .MLK__row > div:not(.separator), .MLK__variant-panel.is-visible .item',
    )
    for (const key of keys) {
      key.style.removeProperty('font-size')
      key.classList.toggle('jp-label', /[ぁ-ヿ一-龯]/.test(key.textContent ?? ''))
    }
    const panel = variantPanel()
    if (panel) layoutVariants(panel, pressed)
    const sizes = new Map<HTMLElement, number>()
    const range = document.createRange()
    for (const key of keys) {
      if (!key.clientWidth || key.querySelector('svg')) continue
      range.selectNodeContents(key)
      const rect = range.getBoundingClientRect()
      const scale = Math.min((key.clientWidth - 5) / rect.width, (key.clientHeight - 3) / rect.height)
      if (scale < 1) sizes.set(key, Math.max(10, Math.floor(parseFloat(getComputedStyle(key).fontSize) * scale * 2) / 2))
    }
    // 上下限の有無で積分記号のサイズが変わらないよう、狭い方に合わせる。
    const pair = [...keys].filter(key => key.classList.contains('integral-key'))
    if (pair.length === 2) {
      const size = Math.min(...pair.map(key => sizes.get(key) ?? parseFloat(getComputedStyle(key).fontSize)))
      for (const key of pair) sizes.set(key, size)
    }
    for (const [key, size] of sizes) key.style.fontSize = size + 'px'
  }
  // MathLive がタブを切り替えたり候補を生成した直後に測る。
  new MutationObserver(records => {
    if (records.some(r => r.type === 'childList' || (r.target as Element).matches('.MLK__layer, .MLK__variant-panel'))) fit()
  }).observe(host, { subtree: true, childList: true, attributeFilter: ['class'] })
  window.addEventListener('resize', fit)
  document.fonts.addEventListener('loadingdone', fit)
}

/** 画面上の数式キーボード（スマホでは入力欄を押すと自動で出る） */
export function setupKeyboard() {
  // body に付けると MathLive が body 自体に下余白を足す。固定した別の領域に描く。
  window.mathVirtualKeyboard.container = document.getElementById('math-keyboard')!
  // MathLive の Tab は空欄が尽きると次の入力欄に移る。画面の ⇥ では式の中に留める。
  document.addEventListener('pointerup', (event) => {
    if (!(event.target instanceof Element) || !event.target.closest('#math-keyboard .next-slot')) return
    const stay = (e: Event) => e.preventDefault()
    document.addEventListener('move-out', stay, true)
    setTimeout(() => document.removeEventListener('move-out', stay, true), 0)
  }, true)
  if (touch) {
    // MathLive は focusin の 300ms 後に再び自動表示する。閉じたときは
    // 数式欄からフォーカスを外し、次に欄をタップしたときに開き直す。
    const kb = window.mathVirtualKeyboard
    let visible = kb.visible
    kb.addEventListener('geometrychange', () => {
      const closed = visible && !kb.visible
      visible = kb.visible
      if (closed && mathFieldFocused()) (document.activeElement as HTMLElement).blur()
    })
    keepKeyboardUntilClosed()
  }
  setupLabelFit(document.getElementById('math-keyboard')!)
  setupKeyTips()
  setupPageMemory()
  setupTabTapGuard()
  setKeyboardDims(3)
  compactNumeric.addEventListener('change', () => {
    window.mathVirtualKeyboard.layouts = keyboardLayouts(keyboardDims)
  })
}

/** 数式キーボードが画面の下端から覆っている高さ（端末の安全領域を含む）。 */
export function keyboardOcclusion(): number {
  const kb = window.mathVirtualKeyboard
  if (!kb.visible || !kb.container) return 0
  const host = kb.container.getBoundingClientRect()
  return Math.ceil(window.innerHeight - host.bottom + kb.boundingRect.height)
}

/**
 * 数式キーボードが覆う高さ（keyboardOcclusion）が変わるたびに onChange を呼ぶ（初めにも 1 回）。止めるときは返した関数を呼ぶ。
 *
 * MathLive の geometrychange だけでは足りない（0.111）: キーボードを出したまま layouts を入れ直すと（スマホの向きを変えて
 * 幅が 560 px をまたいだ・次元が変わった。setKeyboardDims・compactNumeric）、MathLive はキーボードを作り直すが、新しい板
 * （.MLK__plate）を見張り直さない（rebuild は observe を呼ばない。古い板を見張ったまま）。その後の板の高さの変化
 * （向き・キーの高さ 6.5dvh）が届かず、シートとグラフの下端（--keyboard-h・--graph-bottom）が前の高さのまま残っていた
 * （出したまま縦 → 横 → 縦で、キーボードは 306 px なのに 227 px のまま。式の欄がキーボードの下に隠れ、グラフが伸びたまま）。
 * ここでも今の板を見張り、作り直しで板が替わったら見張り直す。窓の大きさが変わったとき（安全領域の下端など）も測り直す
 */
export function watchKeyboardOcclusion(onChange: (height: number) => void): () => void {
  const kb = window.mathVirtualKeyboard
  const host = document.getElementById('math-keyboard')
  const measure = () => onChange(keyboardOcclusion())
  const sizes = new ResizeObserver(measure)
  let plate: Element | null = null
  // 板を見張る相手を今の板にそろえる（見張り始めの 1 回目の知らせでも測る）
  const track = () => {
    const now = host?.querySelector('.MLK__plate') ?? null
    if (now === plate) return
    if (plate) sizes.unobserve(plate)
    plate = now
    if (plate) sizes.observe(plate)
  }
  const update = () => {
    track()
    measure()
  }
  // 作り直し・出し入れでは、キーボードの要素ごと入れ替わる（host の直下）
  const swaps = new MutationObserver(update)
  if (host) swaps.observe(host, { childList: true })
  kb.addEventListener('geometrychange', update)
  window.addEventListener('resize', measure)
  update()
  return () => {
    sizes.disconnect()
    swaps.disconnect()
    kb.removeEventListener('geometrychange', update)
    window.removeEventListener('resize', measure)
  }
}

type KeyboardRow = (string | Partial<VirtualKeyboardKeycap>)[]
type KeyboardLayout = { label: string; tooltip: string } & (
  { rows: KeyboardRow[]; layers?: never } |
  { layers: { id: string; rows: KeyboardRow[] }[]; rows?: never }
)

function numericLayout() {
  const rows: KeyboardRow[] = [
    // よく使う記号（abc タブの文字のページにもある）
    [
      ...COMMON_SYMBOLS.slice(0, 7).map((k) => k as Partial<VirtualKeyboardKeycap>),
      '[separator-5]',
      ...COMMON_SYMBOLS.slice(7).map((k) => k as Partial<VirtualKeyboardKeycap>),
      { latex: 'r', tooltip: '極座標の半径 r（θ と一緒に使うと自動で極座標。r = θ でらせん）' },
    ],
    [
      { latex: 'x', tooltip: '座標 x' },
      { latex: 'y', tooltip: '座標 y' },
      { latex: 'z', tooltip: '座標 z' },
      { latex: 'w', tooltip: '4次元目の座標 w（5次元目からは w₂, w₃, …。「変数」のタブにある）' },
      { latex: 't', tooltip: '媒介変数 t（長押しで u・v・w・t₁・t₂）', variants: ['u', 'v', 'w', 't_1', 't_2'] },
      { latex: 'u', tooltip: '媒介変数 u（曲面）' },
      { latex: 'v', tooltip: '媒介変数 v（曲面）' },
      '[separator-5]',
      '7',
      '8',
      '9',
      { latex: '\\frac{#@}{#?}', label: '÷', tooltip: '割り算（分数）' },
    ],
    [
      { latex: '(', tooltip: '左かっこ（長押しで { } [ ] ⟨ ⟩）', variants: [
        { latex: '\\left\\{#0\\right\\}', label: '{ }' },
        { latex: '\\left[#0\\right]', label: '[ ]' },
        { latex: '\\left\\langle#0\\right\\rangle', label: '⟨ ⟩' },
        { latex: '\\left\\{#0\\mid#?\\right\\}', label: '{ | }' },
      ] },
      { latex: ')', tooltip: '右かっこ（長押しで } ]）', variants: [{ latex: '\\}', label: '}' }, { latex: ']', label: ']' }] },
      { latex: ',', tooltip: 'カンマ（引数・成分の区切り）' },
      { latex: '\\pi', tooltip: '円周率 π（長押しで e・i・∞・φ・r）', variants: ['e', { label: 'i', latex: '\\imaginaryI' }, '\\infty', '\\varphi', 'r'] },
      { latex: '\\imaginaryI', label: 'i', tooltip: '虚数単位 i' },
      { latex: 'e', tooltip: 'ネイピア数 e' },
      {
        latex: '#@_{#?}',
        label: 'x₂',
        tooltip: '添字（w₂ など。文字の後ろに数字を打っても添字になる）。長押しで、直前の文字をベクトルの名前にする（矢印 \\vec・太字 \\mathbf・黒板太字 \\mathbb。どれも同じ名前）',
        variants: [
          { latex: '\\vec{v}', insert: '\\vec{#@}' },
          { latex: '\\mathbf{#@}' },
          { latex: '\\mathbb{#@}' },
        ],
      },
      '[separator-5]',
      '4',
      '5',
      '6',
      TIMES_KEY,
    ],
    [
      { latex: '#@^{2}', label: 'x²', tooltip: '2乗（長押しで 3 乗・逆数・添字）', variants: [{ label: 'x³', insert: '#@^{3}' }, { label: 'x⁻¹', insert: '#@^{-1}' }, { label: 'x₂', insert: '#@_{#?}' }] },
      { latex: '#@^{#?}', label: 'xⁿ', tooltip: 'べき乗（長押しで階乗 !）', variants: ['!'] },
      { latex: '\\sqrt{#0}', label: '√', tooltip: '平方根（長押しで立方根 ∛・n 乗根。奇数乗根は負の数でも実数の根）', variants: ['\\sqrt[3]{#0}', '\\sqrt[#?]{#0}'] },
      { latex: '\\left|#0\\right|', label: '|x|', tooltip: '絶対値' },
      { latex: '=', tooltip: '等号（陰関数・パラメータの定義）。長押しで ' + RELATIONS_JA, variants: RELATIONS },
      {
        latex: 'f',
        tooltip: '関数の名前 f（f(x) = … で定義する。長押しで f(x)・h・ベクトル場の名前 F（矢印・太字・黒板太字。どれも同じ名前で、f とは別））',
        variants: [
          'f\\left(x\\right)',
          'h',
          '\\vec{F}',
          '\\mathbf{F}',
          '\\mathbb{F}',
        ],
      },
      { latex: 'g', tooltip: '関数の名前 g（長押しで g(x)・ベクトル場の名前 G）', variants: ['g\\left(x\\right)', '\\vec{G}'] },
      '[separator-5]',
      '1',
      '2',
      '3',
      MINUS_KEY,
    ],
  ]
  const base = { label: '123', tooltip: '数字と記号' }
  const parameters = ['a', 'b', 'c', 'n']
  const [symbols, ...numberRows] = rows.map((row) => {
    const separator = row.indexOf('[separator-5]')
    return { left: row.slice(0, separator), right: row.slice(separator + 1) }
  })
  const [coordinates, punctuation, powers] = numberRows
  const zeroRow: KeyboardRow = [
    '0', { latex: '.', tooltip: '小数点' },
    PLUS_KEY,
    { label: '[return]', width: 1 },
  ]
  if (!compactNumeric.matches) {
    const wideRows = numberRows.map(({ left, right }, i) =>
      [...left, parameters[i], '[separator-5]', ...right])
    wideRows.push([...quickFunctions(), ...symbols.right, '[separator-5]', ...zeroRow])
    wideRows.push([...symbols.left, parameters[3], ...editKeys()])
    return { ...base, rows: wideRows }
  }

  const pageKey = (label: string, layer: string): Partial<VirtualKeyboardKeycap> => ({
    label, class: 'action small', width: 2, command: ['switchKeyboardLayer', layer],
  })
  return {
    ...base,
    layers: [
      {
        id: 'numeric-basic',
        rows: [
          [...coordinates.left.slice(0, 3), coordinates.left[4], ...coordinates.right],
          [...punctuation.left.slice(0, 4), ...punctuation.right],
          [...powers.left.slice(0, 3), powers.left[4], ...powers.right],
          [powers.left[3], symbols.right[1], punctuation.left[6], powers.left[5], ...zeroRow],
          [...quickFunctions(), pageKey('記号へ ▶', 'numeric-symbols'), ...editKeys()],
        ],
      },
      {
        id: 'numeric-symbols',
        rows: [
          symbols.left,
          [...symbols.right, coordinates.left[3], ...coordinates.left.slice(5)],
          [...punctuation.left.slice(4), powers.left[3], ...powers.left.slice(5), powers.left[4]],
          [fn('ln', '自然対数（底 e）'), fn('exp', '指数関数 eˣ'), '0', '1', ...punctuation.left.slice(0, 3), zeroRow[3]],
          [...parameters, pageKey('◀ 数字へ', 'numeric-basic'), ...editKeys()],
        ],
      },
    ],
  }
}

// 引数の段: 基本は x, y, z, f、反復は f, g, z, N（ほかは pagedLayout の既定）
const FUNCTION_LAYOUT = pagedLayout('func', 'f(x)', FUNCTION_TAB_PAGES.map(page =>
  page.title === '基本' ? { ...page, arguments: argumentKeys('xyzf') }
    : page.title === '反復' ? { ...page, arguments: argumentKeys('fgzN') } : page))

// 表示用の数式と入力用の雛形を分ける。変数の斜体や添字の配置は MathLive に任せる。
const mathLabels = new Map(Object.entries({
  'f′': 'f^{\\prime}', 'x′=': 'x^{\\prime}=', 'y″': 'y^{\\prime\\prime}',
  "x'": 'x^{\\prime}', "x''": 'x^{\\prime\\prime}',
  'φ(n)': '\\varphi(n)', 'C(n,k)': 'C(n,k)', 'S(n,k)': 'S(n,k)', '(mod n)': '(\\mathrm{mod}\\,n)',
  'Yₗᵐ(θ,φ)': 'Y_l^m(\\theta,\\varphi)', 'E(φ,m)': 'E(\\varphi,m)',
  'F(φ,m)': 'F(\\varphi,m)', 'Π(n,φ,m)': '\\Pi(n,\\varphi,m)',
  'ψ(z)': '\\psi(z)', 'ψ⁽ⁿ⁾(z)': '\\psi^{(n)}(z)', 'ζ(s)': '\\zeta(s)', 'ζ(s,a)': '\\zeta(s,a)',
  '∫ₐᵇ': '\\int_a^b', '∫_A': '\\int_A', '∫dx': '\\int', '∫dx+dy': '\\int dx{+}dy',
  '∫_C f ds': '\\int_C f\\,ds', '∫_C F·dr': '\\int_C F{\\cdot}dr', '∮_C F·dr': '\\oint_C F{\\cdot}dr',
  '∬_D': '\\iint_D', '∬_D f dA': '\\iint_D f\\,dA', '∬_S f dS': '\\iint_S f\\,dS',
  '∬_S F·dS': '\\iint_S F{\\cdot}dS', '∯_S F·dS': '\\oiint_S F{\\cdot}dS', '∬ f dx dy': '\\iint f\\,dx\\,dy',
  '∭_V': '\\iiint_V', '∭_V f dV': '\\iiint_V f\\,dV', '∭∇·F': '\\iiint\\nabla{\\cdot}F',
  '∭∇·F dV': '\\iiint\\nabla{\\cdot}F\\,dV', 'max_t': '\\max_t', 'min_t': '\\min_t',
  'F⃗=': '\\vec{F}=', 'v⃗': '\\vec{v}', 'F=0': 'F=0', 'F=0₃': 'F=0_3',
  '∇f': '\\nabla f', '∇·F': '\\nabla{\\cdot}F', '∇×F': '\\nabla{\\times}F',
  'x²': 'x^2', 'x³': 'x^3', 'xⁿ': 'x^n', 'x⁻¹': 'x^{-1}',
  'x₂': 'x_2', 'xₙ': 'x_n', 'xₙᵐ': 'x_n^m', 'x°': 'x^\\circ',
  '|x|': '|x|', '|z|': '|z|', '|a|': '|a|', '‖a‖': '\\Vert a\\Vert',
  'ẋ': '\\dot{x}', 'ẍ': '\\ddot{x}', 'x̣': '\\underset{.}{x}',
  'Aᵀ': 'A^T', 'Aⁿ': 'A^n', 'A⁻¹': 'A^{-1}', 'Aᵢⱼ': 'A_{ij}', 'A†': 'A^\\dagger',
  'Aᶜ': 'A^c', 'A°': 'A^\\circ', 'Ā': '\\bar A', 'A=': 'A=',
  'aₙ': 'a_n', 'aₙ₊₁': 'a_{n+1}', 'z₀=': 'z_0=', 'zₙ': 'z_n', 'zₙ₊₁=': 'z_{n+1}=',
  'Tₙ': 'T_n', 'eⁱᶿ': 'e^{i\\theta}', 'logₐ': '\\log_a', 'ℒ⁻¹': '\\mathcal{L}^{-1}',
  'd/dx': 'd/dx', 'dx/dt': 'dx/dt', 'd²/dx²': 'd^2/dx^2', 'dⁿ/dxⁿ': 'd^n/dx^n',
  'J_F': 'J_F', '∂(x,y)/∂(u,v)': '\\tfrac{\\partial(x,y)}{\\partial(u,v)}', '∂/∂x': '\\partial/\\partial x', '∇²': '\\nabla^2', '∇²f': '\\nabla^2 f',
  'D½': 'D^{1/2}', 'I½': 'I^{1/2}', 'D_q': 'D_q', 'fᐃ': 'f^\\Delta', 'D₊f': 'D_+f', 'D₋f': 'D_-f', 'f′(a+0)': "f'(a{+}0)", '∂f(a)': '\\partial f(a)',
  'n^k̲': 'n^{\\underline{k}}', '[n]_q': '[n]_q', 'δJ/δu': '\\delta J/\\delta u', '⟨Dδ,φ⟩': '\\langle D\\delta,\\varphi\\rangle', 'H′=δ': "H'=\\delta",
  'μ(n)': '\\mu(n)', 'Λ(n)': '\\Lambda(n)', 'σₖ(n)': '\\sigma_k(n)', 'd(n)': 'd(n)', 'ω(n)': '\\omega(n)', 'Ω(n)': '\\Omega(n)', 'd∣n': 'd\\mid n',
  'ω=': '\\omega=', 'dω': 'd\\omega', 'dx∧dy': 'dx{\\wedge}dy', 'ω_p(v)': '\\omega_p(v)', 'F*ω': 'F^{\\ast}\\omega', 'ι_X': '\\iota_X', '𝓛_X': '\\mathcal{L}_X',
  'g=': 'g=', '⋆ω': '\\star\\omega', '⟨α,β⟩': '\\langle\\alpha,\\beta\\rangle', 'X♭': 'X^\\flat', 'ω♯': '\\omega^\\sharp', 'δω': '\\delta\\omega', 'Δ_H': '\\Delta_H',
  '∮_∂D ω': '\\oint_{\\partial D}\\omega', '∫_D dω': '\\int_D d\\omega', '∫_{C₁−C₂}': '\\int_{C_1-C_2}', 'H¹': 'H^1', '∂f': '\\partial f', '∂̄f': '\\bar\\partial f',
  'e₁∧e₂': 'e_1{\\wedge}e_2', '⋀vᵢ': '\\bigwedge v_i', 'Λ²T': '\\Lambda^2T', 'dim Λᵏ': '\\dim\\Lambda^k', 'eⁱ(eⱼ)': 'e^i(e_j)', '⟨v⊗v⟩': '\\langle v{\\otimes}v\\rangle', '𝔽₂ⁿ': '\\mathbb{F}_2^n',
  'v²=g(v,v)': 'v^2=g(v,v)', '−nvn⁻¹': '-nvn^{-1}', 'RvR̃': 'Rv\\tilde R', 'Cl(V,g)': '\\operatorname{Cl}(V,g)', 'a∧b': 'a\\wedge b',
  'Δₓ': '\\Delta_x', 'δₓ': '\\delta_x', '∇ₓ': '\\nabla_x', 'f|ₓ': 'f|_x',
  '𝟙_A': '\\mathbb{1}_A', 'fₓ': 'f_x', 'D₁f': 'D_1f', '(n)ᵣ': '(n)_r',
  'limₓᵧ': '\\lim_{xy}', 'limₙ': '\\lim_n', 'a⁻¹ mod m': 'a^{-1}\\bmod m',
  'f(x)=': 'f(x)=', 'f(z)=': 'f(z)=', 'f∘g': 'f\\circ g', 'f=': 'f=',
  'x ↦ Ax': 'x\\mapsto Ax', 'z ↦': 'z\\mapsto', 'a·b': 'a\\cdot b', 'a×b': 'a\\times b', 'A×B': 'A\\times B',
  '(x,y)': '(x,y)', '(a,b)': '(a,b)', '(a,b,c)': '(a,b,c)', '⟨a,b⟩': '\\langle a,b\\rangle',
  // 文書 21 の RD15 で足したキー（f(x) の整数のページと、∑∫∈ の集合のページ）
  '0.3̇': '0.\\dot{3}', '2⅓': '2\\tfrac{1}{3}', '{x}': '\\{x\\}', '[x]': '[x]', 'ₙCᵣ': '{}_n\\mathrm{C}_r',
  'f:A→B': 'f\\colon A\\to B',
  // 分割と測度（文書 28）の、添字のあるキー
  'Δx_k': '\\Delta x_k', 'Σf(ζ_k)Δx_k': '\\textstyle\\sum f(\\zeta_k)\\Delta x_k', 'ω_f': '\\omega_f', 'ω_f([a,b])': '\\omega_f([a,b])',
  'μ_*(A)': '\\mu_*(A)', '‖f‖_{L^p}': '\\|f\\|_{L^p}', 'D_f': 'D_f', 'f_*μ': 'f_*\\mu', 'μ|_A': '\\mu|_A', '𝟏_A': '\\mathbf{1}_A',
}))

function mathLabel(key: Partial<VirtualKeyboardKeycap>): Partial<VirtualKeyboardKeycap> {
  if (!key.label) return key
  const name = key.label.replace(/^<span>([^<>]+)<\/span>$/, '$1')
  const latex = mathLabels.get(name)
  if (!latex) return key
  // 定義キーの末尾の等号は、通常の二項関係の広い空きを詰める。
  // 積分は本文用の記号にして、上下の添字もキーの中に収める。
  const display = /^[∫∬∭∮∯]/.test(name) ? '\\textstyle ' + latex : latex.replace(/=$/, '\\,{=}')
  const integral = name === '∫ₐᵇ' || name === '∫dx' || name === '∫_A'
  return { ...key, label: undefined, latex: display, insert: key.insert ?? key.latex,
    class: integral ? 'integral-key' : key.class }
}

function keyboardLayouts(dims: number): typeof window.mathVirtualKeyboard.layouts {
  const layouts: KeyboardLayout[] = [
    numericLayout(),
    variablesLayout(dims),
    FUNCTION_LAYOUT,
    CALC_LAYOUT,
    MATRIX_LAYOUT,
    SPECIAL_LAYOUT,
    ABC_LAYOUT,
  ]
  const rowCount = Math.max(...layouts.flatMap((layout) =>
    layout.layers ? layout.layers.map((layer) => layer.rows.length) : [layout.rows.length],
  ))
  // 操作キーやページ送りが並ぶ最終行を、全タブで同じ高さに置く。
  const padRows = (rows: KeyboardRow[]): KeyboardRow[] => [
    ...rows.slice(0, -1),
    ...Array.from({ length: rowCount - rows.length }, () => []),
    ...rows.slice(-1),
  ].map(row => row.map(key => {
    if (typeof key === 'string') return key
    // 大きな演算子には実際に入力される上限・下限の欄を描く。
    if (key.label && /^[⋂⋃⋀⋁⨆⨁⨂⨀⨄]$/.test(key.label)) {
      const limits = key.insert?.includes('^') ? 'both' : 'lower'
      return { ...key, label: `<span class="indexed-op ${limits}">${key.label}</span>` }
    }
    if (!Array.isArray(key.variants)) return mathLabel(key)
    const variants = key.variants.map((variant, i) => {
      if (typeof variant !== 'string') return mathLabel(variant)
      if (variant === '#@^{#?}') return { latex: 'x^n', insert: variant }
      if (variant === '#@^{2}' || variant === '#@^{3}') return { latex: variant.replace('#@', 'x'), insert: variant }
      const label = key === NEWTON ? ['緩和', '2変数'][i]
        : key.label === '外心' ? ['内心', '垂心'][i]
        : key.label === 'meet' ? '2曲線'
        : variant.startsWith('\\oiint') ? (variant.includes('cdot') ? '∯ F·dS' : '∯ dS')
        : variant.startsWith('\\oint') ? (variant.includes('cdot') ? '∮ F·dr' : '∮ ds')
        : variant.startsWith('\\mathbf{F}\\left') ? '𝐅='
        : variant.startsWith('\\mathbb{F}\\left') ? '𝔽=' : undefined
      return label ? { insert: variant, label, class: 'small' } : variant
    })
    return { ...mathLabel(key), variants, class: ((key.class ?? '') + ' has-variants').trim() }
  }))
  return layouts.map((layout) => {
    if (layout.layers) {
      return { ...layout, layers: layout.layers.map((layer) => ({ ...layer, rows: padRows(layer.rows) })) }
    }
    return { ...layout, rows: padRows(layout.rows) }
  })
}

// スマホは自動、PC は画面上のキーボードが必要なときにボタンで開く。

/** 指で操作する画面か（MathLive に任せる） */
const touch = window.matchMedia('(pointer: coarse)').matches
const mathFieldFocused = () => document.activeElement?.tagName === 'MATH-FIELD'

/** 文字を打つ欄（数式の欄でないもの）か。端末の文字のキーボードが出るので、数式キーボードは閉じる */
function isTextEntry(target: EventTarget | null): boolean {
  if (!(target instanceof HTMLElement) || target.tagName === 'MATH-FIELD') return false
  if (target instanceof HTMLTextAreaElement || target.isContentEditable) return true
  return target instanceof HTMLInputElement &&
    !['checkbox', 'radio', 'range', 'button', 'submit', 'reset', 'color', 'file', 'image'].includes(target.type)
}

/** 最後に数式キーボードで打っていた入力欄（指の画面だけ。keepKeyboardUntilClosed） */
let lastField: HTMLElement | null = null

/**
 * 指の画面（スマホ）では、数式キーボードを閉じるのは、閉じるキー・入力欄の横のキーボードのボタン・シートのつまみ・
 * 文字を打つ欄に移ったとき（端末のキーボードが出る）だけにする（文書 24 の D2。キーボードの開閉でシートが動くので、
 * ほかの操作で閉じるとシートが跳ぶ）。
 *
 * MathLive（0.111）は、入力欄からフォーカスが外れると 300 ms 後にキーボードを閉じる（document の focusout）。
 * グラフ・⚙・設定のボタン・式の設定（パネルにフォーカスを移す）を押すと外れ、約 0.45 秒後にキーボードが閉じて
 * シートと設定のカードが 306 px 下へ跳んでいた。入力欄の focusout が document に届く前に止める（html の泡の段。
 * 入力欄自身の blur・focusout は今までどおり届く）。
 * 外れたままキーを押したときは、最後の入力欄に戻してから打つ（MathLive はフォーカスのある入力欄にだけ打つ）。
 * 最後の入力欄が見えない（式の設定を開いている・設定のカードに覆われた・消した）ときは戻さない（見えない欄に打たない）
 */
function keepKeyboardUntilClosed() {
  const kb = window.mathVirtualKeyboard
  document.addEventListener('focusin', (e) => {
    if (e.target instanceof HTMLElement && e.target.tagName === 'MATH-FIELD') lastField = e.target
    else if (isTextEntry(e.target) && kb.visible) kb.hide()
  })
  document.documentElement.addEventListener('focusout', (e) => {
    if (e.target instanceof HTMLElement && e.target.tagName === 'MATH-FIELD') e.stopPropagation()
  })
  /** このキーの押し始めで戻した入力欄 */
  let refocused: MathfieldElement | null = null
  document.getElementById('math-keyboard')!.addEventListener('pointerdown', () => {
    refocused = null
    if (mathFieldFocused() || !(lastField instanceof MathfieldElement) || !lastField.isConnected || !fieldShown(lastField)) return
    lastField.focus() // MathfieldElement.focus は引数を取らない（欄を nearest で見せる。真ん中が見えている欄なので、動いても少し）
    refocused = lastField
  }, true)
  // MathLive は、フォーカスの 60 ms 後に入力欄をキーボードにつなぐ（0.111 の onFocus）。それより速いタップのキーは
  // どの入力欄にも届かないので、まだつながっていなければここで送る（キーボード自身への命令（タブ・閉じる）は送らない）
  kb.addEventListener('math-virtual-keyboard-command', (e) => {
    const field = refocused
    refocused = null
    const command = (e as CustomEvent).detail
    const name = String(Array.isArray(command) ? (command[0] === 'performWithFeedback' ? command[1] : command[0]) : command)
    if (!field || /VirtualKeyboard|KeyboardLayer/.test(name)) return
    const inner = (field as unknown as { _mathfield?: { connectedToVirtualKeyboard?: boolean } })._mathfield
    if (inner?.connectedToVirtualKeyboard === false) field.executeCommand(command)
  })
}

/** 入力欄が見えているか（真ん中が、ほかのもの（設定のカード・キーボード）に覆われず、隠されていない。指の板 .tap-cover は欄の一部） */
function fieldShown(field: HTMLElement): boolean {
  const r = field.getBoundingClientRect()
  const hit = document.elementFromPoint(r.left + r.width / 2, r.top + r.height / 2)
  return !!hit && (field.contains(hit) || (hit.classList.contains('tap-cover') && hit.parentElement === field.parentElement))
}

/**
 * 指の画面で数式を編集している間のグラフのタップ（押した点・札を含む）では、入力欄からフォーカスを外さない
 * （文書 24 の D2。キーボードは閉じず、カーソルも残る）。グラフの mousedown で呼ぶ。PC の並びは変えない
 */
export function keepFieldFocus(e: MouseEvent) {
  if (touch && mathFieldFocused() && !isTextEntry(e.target)) e.preventDefault()
}

/** 入力欄に設定するキーボードの出し方 */
export function keyboardPolicy(): 'auto' | 'manual' {
  return touch ? 'auto' : 'manual'
}

/** 入力欄から出たとき（PC では、ほかの入力欄に移ったのでなければキーボードを閉じる） */
export function keyboardOnBlur() {
  if (touch) return
  setTimeout(() => {
    const kb = window.mathVirtualKeyboard
    if (!mathFieldFocused() && kb.visible) kb.hide()
  }, 0)
}
