<script lang="ts">
  // 11 本から 100 本までの軸を持つ空間の操作（中身は manyAxes.ts）: 回す平面を名前で探すボタン・角のつまみと、
  // 押すと下に重なる「軸」の欄（画面の 3 本・奥行き・色・断面の値・超立方体・2 次式）。開いてもつまみの位置は動かない
  import { axisName, cubePart, cubeText, depthAxis, findAxis, findPlane, planeName, wideAxes, turnsOf, type ManyAxes } from './manyAxes'
  import type { NdView } from './ndView'
  import type { Space } from './types'

  interface Props {
    view: NdView
    space: Space
    half: number
    onTurn: (turn: Record<string, number>) => void
    onEqual: () => void
    onMany: (change: Partial<ManyAxes>) => void
    onSliceAt: (k: number, v: number) => void
    /** 奥行きの向き（ndMix.ts）に座標 k を混ぜる角（度。0 なら外す） */
    onMix: (k: number, deg: number) => void
  }
  let { view, space, half, onTurn, onEqual, onMany, onSliceAt, onMix }: Props = $props()

  let open = $state<'plane' | 'axes' | null>(null)
  let root = $state<HTMLElement>()
  let chosen = $state<string | null>(null)
  /** 最近選んだ平面（新しい順。この画面を開いている間だけ） */
  let recent = $state<string[]>([])
  let wanted = $state('')
  const shown = $derived(wideAxes(space, view))
  const depth = $derived(depthAxis(space, view))
  /** 奥行きの向きに混ぜている座標（この欄で変えるのは、番号の一番若いもの） */
  const mixed = $derived(Object.keys(view.mix?.at ?? {}).map(Number).find((k) => k < view.n && k !== depth && !shown.includes(k)))
  const first = $derived([shown[0], depth].sort((a, b) => a - b).join('.'))
  const plane = $derived(chosen && Number(chosen.split('.')[1]) < view.n ? chosen : first)
  const angle = $derived(view.turn?.[plane] ?? 0)
  const used = $derived(turnsOf(view).map(([i, j]) => `${i}.${j}`))
  const found = $derived(findPlane(wanted, view.n))
  const others = $derived(recent.filter((k) => !used.includes(k) && Number(k.split('.')[1]) < view.n))
  function choose(key: string) {
    chosen = key
    recent = [key, ...recent.filter((k) => k !== key)].slice(0, 6)
    wanted = ''
    open = null
  }

  /** 断面の値を動かす座標 */
  let cutAxis = $state<number | null>(null)
  const cut = $derived(cutAxis !== null && cutAxis < view.n && !shown.includes(cutAxis) ? cutAxis : Array.from({ length: view.n }, (_, k) => view.n - 1 - k).find((k) => !shown.includes(k))!)
  const cutValue = $derived(cut < space.dims ? (space.slice[cut] ?? 0) : (view.many?.at?.[cut] ?? 0))
  const cuts = $derived(Array.from({ length: view.n }, (_, k) => k).filter((k) => !shown.includes(k) && (k < space.dims ? space.slice[k] : (view.many?.at?.[k] ?? 0)) !== 0))
  const num = (v: number) => String(+v.toFixed(3)).replace('-', '−')

  /** 軸の名前の欄: 読めた名前だけを使い、欄にはいつも今の軸を書く */
  function pick(e: Event & { currentTarget: HTMLInputElement }, now: number | undefined, use: (k: number) => void, clear?: () => void) {
    const text = e.currentTarget.value
    const k = findAxis(text, view.n)
    if (k !== null) use(k)
    else if (text.trim() === '' && clear) clear()
    e.currentTarget.value = k !== null ? axisName(k) : text.trim() === '' && clear ? '' : now === undefined ? '' : axisName(now)
  }
  function setShown(at: number, k: number) {
    const next = [...shown] as [number, number, number]
    const twin = next.indexOf(k)
    // もう画面にある軸なら、入れ替える
    if (twin >= 0) next[twin] = next[at]
    next[at] = k
    onMany({ axes: next })
  }
  function setPart(at: number, k: number) {
    const next = [...cubePart(space, view)]
    const twin = next.indexOf(k)
    if (twin >= 0) next[twin] = next[at]
    next[at] = k
    onMany({ part: next as [number, number, number, number] })
  }
</script>

<svelte:window onpointerdown={(e) => { if (open && root && !root.contains(e.target as Node)) open = null }} />

{#snippet axisField(label: string, now: number | undefined, use: (k: number) => void, clear?: () => void)}
  <label class="axis"><span>{label}</span><input type="text" value={now === undefined ? '' : axisName(now)} placeholder={clear ? 'なし' : ''} autocapitalize="off" autocomplete="off" spellcheck="false" aria-label="{label}にする軸（x100・w97 など）" onchange={(e) => pick(e, now, use, clear)} /></label>
{/snippet}

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="many" bind:this={root} onkeydown={(e) => { if (e.key === 'Escape' && open) { e.stopPropagation(); open = null } }}>
  <div class="bar">
    <button class="plane" aria-haspopup="dialog" aria-expanded={open === 'plane'} title="世界を回す平面を、軸の名前で選ぶ" onclick={() => (open = open === 'plane' ? null : 'plane')}>{planeName(plane)}</button>
    <input type="range" min="-180" max="180" step="1" value={angle} aria-label="{planeName(plane)} の平面で世界を回す角" oninput={(e) => onTurn({ ...view.turn, [plane]: e.currentTarget.valueAsNumber })} />
    <output>{Math.round(angle)}°</output>
    <button class="tool" aria-haspopup="dialog" aria-expanded={open === 'axes'} title="画面の軸・奥行き・色・断面の値・超立方体" onclick={() => (open = open === 'axes' ? null : 'axes')}>軸</button>
    <button class="tool" title="世界の回転を戻す" aria-label="世界の回転を戻す" disabled={!view.turn} onclick={() => onTurn({})}>⟲</button>
  </div>
  {#if open === 'plane'}
    <div class="card" role="dialog" aria-label="回す平面">
      <form onsubmit={(e) => { e.preventDefault(); if (found) choose(found) }}>
        <!-- svelte-ignore a11y_autofocus -->
        <input type="text" bind:value={wanted} autofocus placeholder="x1 x100" autocapitalize="off" autocomplete="off" spellcheck="false" aria-label="平面の 2 本の軸の名前" />
        <button class="go" disabled={!found}>{found ? planeName(found) : '選ぶ'}</button>
      </form>
      <p>{view.n} 本の軸の平面は {(view.n * (view.n - 1)) / 2} 組。2 本の軸の名前で選びます</p>
      {#if used.length > 0}
        <h4>回している平面</h4>
        <div class="chips">{#each used as k (k)}<button aria-pressed={k === plane} onclick={() => choose(k)}>{planeName(k)} {Math.round(view.turn?.[k] ?? 0)}°</button>{/each}</div>
      {/if}
      {#if others.length > 0}
        <h4>最近使った平面</h4>
        <div class="chips">{#each others as k (k)}<button aria-pressed={k === plane} onclick={() => choose(k)}>{planeName(k)}</button>{/each}</div>
      {/if}
    </div>
  {:else if open === 'axes'}
    <div class="card" role="dialog" aria-label="軸の設定">
      <div class="fields">
        {@render axisField('横', shown[0], (k) => setShown(0, k))}
        {@render axisField('奥', shown[1], (k) => setShown(1, k))}
        {@render axisField('縦', shown[2], (k) => setShown(2, k))}
        {@render axisField('奥行き', depth, (k) => onMany({ depth: k }))}
        {@render axisField('混ぜる軸', mixed, (k) => { if (!shown.includes(k) && k !== depth) onMix(k, 45) }, () => mixed !== undefined && onMix(mixed, 0))}
        {@render axisField('色', view.many?.color, (k) => onMany({ color: k }), () => onMany({ color: undefined }))}
        <button class="equal" title="画面の 3 本・奥行き・回している軸を、画面の中で同じ長さに見せる" onclick={onEqual}>等長</button>
      </div>
      <h4>断面の値（等式・不等式を切る所）</h4>
      <div class="cut">
        <input type="text" value={axisName(cut)} autocapitalize="off" autocomplete="off" spellcheck="false" aria-label="断面の値を決める軸" onchange={(e) => pick(e, cut, (k) => (cutAxis = k))} />
        <input type="range" min={-half} max={half} step={half / 100} value={cutValue} aria-label="{axisName(cut)} の値" oninput={(e) => onSliceAt(cut, +e.currentTarget.valueAsNumber.toPrecision(6))} />
        <output>{num(cutValue)}</output>
        <button class="tool" disabled={cuts.length === 0} aria-label="断面の値をすべて 0 に戻す" title="断面の値を、全部の座標で 0 に戻す" onclick={() => { for (const k of cuts) onSliceAt(k, 0) }}>⟲</button>
      </div>
      <p class="fixed">{cuts.length === 0 ? '隠れた座標は、すべて 0' : `0 でない: ${cuts.slice(0, 4).map(axisName).join('・')}${cuts.length > 4 ? ` ほか ${cuts.length - 4} 個` : ''}`}</p>
      <div class="two" role="radiogroup" aria-label="2 次式の描き方">
        <span>2 次式</span>
        <button role="radio" aria-checked={!view.many?.quadric} title="隠れた座標を、上の値で止めた切り口" onclick={() => onMany({ quadric: undefined })}>断面</button>
        <button role="radio" aria-checked={view.many?.quadric === 'shadow'} title="隠れた座標がどの値でもよいときに見える範囲。式から求める" onclick={() => onMany({ quadric: 'shadow' })}>射影</button>
      </div>
      <div class="two" role="radiogroup" aria-label="超立方体の描き方">
        <span>超立方体</span>
        <button role="radio" aria-checked={!view.many?.cube} onclick={() => onMany({ cube: undefined })}>1 頂点の辺</button>
        <button role="radio" aria-checked={view.many?.cube === 'part'} onclick={() => onMany({ cube: 'part' })}>4 本の軸</button>
      </div>
      <p>{cubeText(space, view)}</p>
      {#if view.many?.cube === 'part'}
        <div class="fields four">
          {#each cubePart(space, view) as k, i (i)}{@render axisField(`${i + 1} 本目`, k, (j) => setPart(i, j))}{/each}
        </div>
      {/if}
    </div>
  {/if}
</div>

<style>
  .many { position: fixed; top: 100px; right: 12px; z-index: 5; font-size: 13px; color: var(--text) }
  .bar { display: flex; align-items: center; gap: 6px; height: 36px; padding: 0 4px; border: 1px solid var(--border-strong); border-radius: 8px; background: var(--panel); font-weight: 600 }
  button, input[type='text'] { font: inherit; color: var(--text) }
  button { background: none; border: none; cursor: pointer }
  .bar .plane { width: 84px; height: 32px; padding: 0 4px; white-space: nowrap; border-radius: 6px }
  .bar input { width: 104px }
  output { width: 40px; flex: none; text-align: right; font-variant-numeric: tabular-nums }
  .tool { height: 32px; min-width: 32px; padding: 0 6px; border-radius: 6px }
  button:hover:not(:disabled), [aria-expanded='true'], [aria-pressed='true'], [aria-checked='true'] { background: var(--hover) }
  button:disabled { opacity: 0.35; cursor: default }
  .card { position: absolute; top: 40px; right: 0; width: min(320px, calc(100vw - 24px)); max-height: calc(100dvh - 160px); box-sizing: border-box; overflow-y: auto; padding: 10px; border: 1px solid var(--border-strong); border-radius: 8px; background: var(--panel); box-shadow: 0 6px 28px rgb(0 0 0 / 0.2) }
  form { display: flex; gap: 6px }
  input[type='text'] { min-width: 0; height: 32px; box-sizing: border-box; padding: 0 6px; border: 1px solid var(--border); border-radius: 6px; background: var(--panel) }
  form input { flex: 1 }
  .go, .equal { height: 32px; padding: 0 10px; border: 1px solid var(--border); border-radius: 6px }
  .go { width: 96px }
  h4 { margin: 10px 0 4px; font-size: 12px; font-weight: 600; color: var(--muted) }
  p { margin: 6px 0 0; font-size: 12px; line-height: 1.5; color: var(--muted) }
  .chips { display: flex; flex-wrap: wrap; gap: 4px }
  .chips button { min-height: 32px; padding: 0 8px; border: 1px solid var(--border); border-radius: 6px }
  .fields { display: grid; grid-template-columns: repeat(3, 1fr); gap: 6px; align-items: end }
  .four { grid-template-columns: repeat(4, 1fr); margin-top: 6px }
  .axis { display: flex; flex-direction: column; gap: 2px; min-width: 0 }
  .axis span { font-size: 12px; color: var(--muted) }
  .cut { display: flex; align-items: center; gap: 6px }
  .cut input[type='text'] { width: 64px }
  .cut input[type='range'] { flex: 1; min-width: 0 }
  .cut output { width: 48px }
  .fixed { white-space: nowrap; overflow: hidden; text-overflow: ellipsis }
  .two { display: flex; align-items: center; margin-top: 8px }
  .two span { width: 72px; color: var(--muted) }
  .two button { flex: 1; min-height: 32px; border-radius: 6px }
  button:focus-visible, input:focus-visible { outline: 2px solid var(--ink); outline-offset: -2px }
  @media (max-width: 560px), (max-width: 720px) and (min-height: 501px) {
    /* 下の式のパネル（高さは App の --graph-bottom）に隠れない高さまで。続きは中で送る */
    .card { max-height: max(120px, calc(100dvh - var(--graph-bottom, 0px) - 152px)) }
  }
</style>
