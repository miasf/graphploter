<script lang="ts">
  // どの空間から見るか（計画 ND の NV2。中身は ndView.ts）: 2D / 3D の切り替えの右の ▾ と、4D 以上のときの［座標を保つ｜透視］
  import { coordName, prettyName } from './params'
  import { MAX_VIEW_DIMS, modeOf, observedAxes, planesOf, secondDepth, strengthOf, type NdView } from './ndView'
  import { strength2Of } from './ndStages'
  import { axisShare, lensDistance, ndAxisColor, type NdLens } from './ndFrame'
  import { axisName, DENSE_AXES, isMany, type ManyAxes } from './manyAxes'
  import ManyAxesBar from './ManyAxesBar.svelte'
  import { depthText, isMixed, type DepthMix } from './ndMix'
  import { holdPeek } from './holdPeek'
  import type { Space } from './types'

  interface Props {
    flat: boolean
    view: NdView | undefined
    space: Space
    /** 2: 2D・3: 3D・4〜: その次元の空間から見る */
    onDims: (n: number) => void
    onLook: (look: NdView['look']) => void
    /** 計測: 遠近感を全部外して見る（強さ・見方は覚えたまま） */
    measuring: boolean
    onMeasure: (on: boolean) => void
    /** 押し続けている間だけ反対の見方を覗く。始めと終わりに 1 回ずつ */
    onPeek: () => void
    /** 範囲の箱: 無しなら世界と一緒に回る、screen なら画面に固定 */
    onRange: (range: NdView['range']) => void
    /** 世界全体の回転（座標の組 '0.3' → 度） */
    onTurn: (turn: Record<string, number>) => void
    /** 今の変換（軸ごとの見えている割合を出す） */
    lens: NdLens | null
    /** 視点を動かすつまみの幅（隠れた座標の範囲の半幅） */
    half: number
    /** 選んだ面（座標の組 '0.3'）。その面の格子を足す。視点を動かす向きを選んだら null */
    onPlane: (plane: string | null) => void
    /** 奥行きにする座標（画面に出していない座標が 2 つ以上あるとき） */
    onDepth: (k: number) => void
    /** 2 段目の透視の奥行きにする座標（undefined なら 1 段だけ）と、段ごとの透視の強さ（%） */
    onSecond: (k: number | undefined) => void
    onStrength: (stage: 1 | 2, v: number) => void
    /** 奥行きの向き（見えない座標の 1 次結合。ndMix.ts）。undefined ならもとの射影に戻す */
    onMix: (mix: DepthMix | undefined) => void
    /** 視点の移動（世界の座標の番号 → 量） */
    onEye: (eye: Record<string, number>) => void
    /** 世界の回転と視点を、初めの姿勢に戻す */
    onHome: () => void
    /** 全部の軸を同じ長さに見せる */
    onEqual: () => void
    /** 軸が多いとき（manyAxes.ts）の項目と、断面の値 */
    onMany: (change: Partial<ManyAxes>) => void
    onSliceAt: (k: number, v: number) => void
    /** 向きを巡る・探す・覚える欄を開く（NdTour.svelte） */
    onTour: () => void
    /** 超立方体を 6 つの向きで比べる札（NdSix.svelte）を開く */
    onSix: () => void
    /** 2 つの見方を並べて比べているか（CompareBar.svelte） */
    comparing: boolean
    onCompare: () => void
    /** 狭い画面で、その札が［座標を保つ｜透視］・世界の回転の欄に重なっている（閉じるまで出さない） */
    covered: boolean
  }
  let { flat, view, space, onDims, onLook, measuring, onMeasure, onPeek, onRange, onTurn, onEqual, lens, half, onPlane, onDepth, onSecond, onStrength, onMix, onEye, onHome, onMany, onSliceAt, onTour, onSix, comparing, onCompare, covered }: Props = $props()

  let open = $state(false)
  let root = $state<HTMLElement>()
  let button = $state<HTMLButtonElement>()
  const mode = $derived(modeOf(flat, view))
  /** n 次元の欄の数（4・5 と、式が使う次元より先） */
  const more = $derived(view && view.n > 5 ? view.n : Math.max(6, space.dims))
  const names = (n: number) => n > DENSE_AXES ? `${axisName(0)}・${axisName(1)}・…・${axisName(n - 1)}` : observedAxes(space, n).map((k) => prettyName(coordName(k))).join('・')
  const items = $derived([
    { n: 2, id: '2d', label: '2D', note: '平面。切り口か、真上からの投影' },
    { n: 3, id: '3d', label: '3D', note: '横・奥・縦の 3 つの座標' },
    { n: 4, id: '4d', label: '4D', note: names(4) },
    { n: 5, id: '5d', label: '5D', note: names(5) },
    { n: more, id: 'nd', label: `${more}D`, note: names(more) },
  ])
  /** 世界を回す面（初めは、画面の横と奥行き） */
  let chosen = $state('0.3')
  const planes = $derived(view && !isMany(view) ? planesOf(space, view.n).map(([i, j]) => ({ key: `${i}.${j}`, name: prettyName(coordName(i)) + prettyName(coordName(j)) })) : [])
  /** 奥行きにできる座標と、今の奥行き。4 次元では 1 つしか無いので出さない */
  const behind = $derived(view && !isMany(view) && view.n > 4 ? observedAxes(space, view.n).slice(3) : [])
  const depth = $derived(view ? observedAxes(space, view.n, view.depth)[3] : 3)
  /** 2 段目の奥行き（選んでいなければ undefined） */
  const second = $derived(view && secondDepth(space, view))
  /** 透視の強さを動かしているときの段 */
  const stage = $derived(behind.length === 0 ? 0 : chosen === 'k1' ? 1 : chosen === 'k2' && second !== undefined ? 2 : 0)
  /** 奥行きの向きに混ぜる座標の角を動かしているとき、その座標 */
  const hidden = $derived(view && !isMany(view) ? [depth, ...observedAxes(space, view.n).slice(3).filter((k) => k !== depth)] : [])
  const mixing = $derived(chosen[0] === 'm' && hidden.slice(1).includes(Number(chosen.slice(1))) ? chosen.slice(1) : null)
  const mixed = $derived(isMany(view) ? !!view?.mix : isMixed(view, hidden))
  const coordText = (k: number) => (isMany(view) ? axisName(k) : prettyName(coordName(k)))
  /** 向きの式と、倍率 */
  const mixText = $derived(lens && (mixed || mixing) ? `${depthText(lens.world[lens.depth], coordText, lens.at)}` : '')
  const setMix = (k: number, deg: number) => onMix({ ...view?.mix, at: { ...view?.mix?.at, [k]: deg } })
  /** 軸が多いとき: 0 にした座標は外し、無くなればもとの射影 */
  const mixMany = (k: number, deg: number) => {
    const all: Record<string, number> = { ...view?.mix?.at, [k]: deg }
    const at = Object.fromEntries(Object.entries(all).filter(([, a]) => a !== 0))
    onMix(Object.keys(at).length > 0 ? { at } : undefined)
  }
  const factorText = $derived.by(() => {
    if (!lens || !(lens.distance > 0)) return '1（遠近感なし）'
    const two = lens.second && ` − ${coordText(lens.second.depth)}′/${+lens.second.distance.toPrecision(3)}`
    return `1/(1 − d/${+lens.distance.toPrecision(3)}${two ?? ''})`
  })
  const plane = $derived(stage || mixing || planes.some((p) => p.key === chosen) || (!chosen.includes('.') && view && observedAxes(space, view.n).includes(Number(chosen))) ? chosen : (planes[2]?.key ?? ''))
  /** 動かしている物: 座標の組（回す面）か、1 つの座標（視点を動かす向き） */
  const eye = $derived(stage || mixing || plane.includes('.') ? null : plane)
  const angle = $derived(eye ? (view?.eye?.[eye] ?? 0) : (view?.turn?.[plane] ?? 0))
  const turned = $derived(!!view?.turn || !!view?.eye)
  const lines = $derived(view && !isMany(view) ? observedAxes(space, view.n).map((k) => ({ key: `${k}`, name: prettyName(coordName(k)) })) : [])
  /** 平面・視点の欄で選んだとき。「奥行き」の項目なら、奥行きを替えて、画面の横とその座標の面を選ぶ */
  function pick(e: Event & { currentTarget: HTMLSelectElement }) {
    const v = e.currentTarget.value
    if (v.startsWith('s')) {
      // 2 段目を選んだら、続けてその強さを動かせる
      const k = v === 's' ? undefined : Number(v.slice(1))
      chosen = k === undefined ? (planes[2]?.key ?? '') : 'k2'
      onSecond(k)
      e.currentTarget.value = chosen
      onPlane(chosen.includes('.') ? chosen : null)
      return
    }
    if (v === 'flip') {
      // 見えない座標が 1 つだけの 4 次元: 選べる向きは正と負の 2 つ
      if (view?.mix?.at[depth] === 180) onMix(undefined)
      else setMix(depth, 180)
      e.currentTarget.value = chosen = plane
      return
    }
    if (v.startsWith('d')) {
      const k = Number(v.slice(1))
      chosen = [space.axes[0], k].sort((a, b) => a - b).join('.')
      onDepth(k)
      e.currentTarget.value = chosen
      onPlane(chosen)
      return
    }
    chosen = v
    onPlane(v.includes('.') ? v : null)
  }
  const percent = (v: number) => Math.round(v * 100)
  function choose(n: number) {
    onDims(n)
    open = false
    button?.focus()
  }
  function keys(e: KeyboardEvent) {
    if (e.key === 'Escape') {
      e.stopPropagation()
      open = false
      button?.focus()
      return
    }
    const step = e.key === 'ArrowDown' ? 1 : e.key === 'ArrowUp' ? -1 : 0
    if (!step) return
    e.preventDefault()
    const all = [...(root?.querySelectorAll<HTMLButtonElement>('[role^="menuitem"]') ?? [])]
    all[(all.indexOf(document.activeElement as HTMLButtonElement) + step + all.length) % all.length]?.focus()
  }
</script>

<svelte:window onpointerdown={(e) => { if (open && root && !root.contains(e.target as Node)) open = false }} />

<div class="nd-menu" bind:this={root}>
  <button class="arrow" bind:this={button} aria-haspopup="menu" aria-expanded={open} aria-label="見る空間の次元を選ぶ（今は {mode === 'nd' ? `${view?.n}D` : mode.toUpperCase()}）" title="見る空間の次元" onclick={() => (open = !open)}>▾</button>
  {#if open}
    <div class="menu" role="menu" tabindex="-1" aria-label="見る空間の次元" onkeydown={keys}>
      {#each items as it (it.id)}
        <div class="line" class:selected={mode === it.id}>
          <button class="item" role="menuitemradio" aria-checked={mode === it.id} onclick={() => choose(it.n)}><b>{it.label}</b><span>{it.note}</span></button>
          {#if it.id === 'nd'}
            <button class="step" aria-label="次元を減らす" disabled={more <= 6} onclick={() => onDims(more - 1)}>−</button>
            <input class="count" type="number" min="6" max={MAX_VIEW_DIMS} value={more} aria-label="次元の数（{MAX_VIEW_DIMS} まで）" onchange={(e) => { const v = e.currentTarget.valueAsNumber; const n = Number.isFinite(v) ? Math.min(MAX_VIEW_DIMS, Math.max(6, Math.round(v))) : more; e.currentTarget.value = String(n); onDims(n) }} />
            <button class="step" aria-label="次元を増やす" disabled={more >= MAX_VIEW_DIMS} onclick={() => onDims(more + 1)}>＋</button>
          {/if}
        </div>
      {/each}
      {#if view && !flat}
        <div class="range" role="group" aria-label="範囲の箱">
          <span>範囲の箱</span>
          <button role="menuitemradio" aria-checked={!view.range} class:selected={!view.range} title="{view.n} 次元の箱。世界を回すと、箱も一緒に回る" onclick={() => onRange(undefined)}>世界と一緒に回す</button>
          <button role="menuitemradio" aria-checked={view.range === 'screen'} class:selected={view.range === 'screen'} title="3D と同じ直方体のまま。世界を回すと、中に見える所が変わる" onclick={() => onRange('screen')}>画面に固定</button>
        </div>
        {#if !isMany(view)}<button class="item six" role="menuitem" title="4 次元の超立方体を、6 つの座標平面で同じ角だけ回して並べる" onclick={() => { onSix(); open = false; button?.focus() }}>6 つの向きで比べる</button>{/if}
      {/if}
      {#if view && !isMany(view) && !flat}<button class="item" role="menuitem" onclick={() => { open = false; onTour() }}>向きを巡る・探す・覚える…</button>{/if}
      {#if !view && !flat}<button class="item six" role="menuitemcheckbox" aria-checked={measuring} title="奥にある物も手前の物も同じ長さに描く平行投影。遠近感の強さは覚えたまま" onclick={() => { onMeasure(!measuring); open = false; button?.focus() }}>{measuring ? '計測を終わる（遠近感を戻す）' : '計測（遠近感を外す）'}</button>{/if}
      {#if !flat}<button class="item six" role="menuitemcheckbox" aria-checked={comparing} title="図を 2 枚に並べる。右は、遠近感なし・上から・横から{view ? '・前の回転・軸の入れ替え・覚えた向き' : ''}から選ぶ" onclick={() => { onCompare(); open = false; button?.focus() }}>{comparing ? '見方を比べるのを終わる' : '見方を比べる'}</button>{/if}
      <p>見方だけが変わります。式・回転・断面の値は、そのまま残ります</p>
    </div>
  {/if}
</div>
{#snippet measure()}
  <button class="measure" class:selected={measuring} aria-pressed={measuring} title="遠近感を全部外して、長さ・平行・対称を見比べる。もう一度押すと前の見方に戻る。押し続けている間だけ反対の見方を覗ける" use:holdPeek={onPeek} onclick={() => onMeasure(!measuring)}>計測</button>
{/snippet}
{#if !view && !flat && measuring}
  <div class="nd-look">{@render measure()}</div>
{/if}
{#if view && !flat && !covered}
  <div class="nd-look">
    {@render measure()}
    <div role="radiogroup" aria-label="隠れた座標の扱い（見ている座標: {names(view.n)}）">
      <button role="radio" aria-checked={!measuring && view.look === 'keep'} class:selected={!measuring && view.look === 'keep'} title="隠れた座標を落とすだけ。画面の 3 つの座標の値は、元の点のまま" onclick={() => onLook('keep')}>座標を保つ</button>
      <button role="radio" aria-checked={!measuring && view.look === 'lens'} class:selected={!measuring && view.look === 'lens'} title="隠れた座標の向きに視点を置く。視点に近い点ほど大きく見える（式の点は動かない）" onclick={() => onLook('lens')}>透視</button>
    </div>
  </div>
  {#if isMany(view)}
    <ManyAxesBar {view} {space} {half} {onTurn} {onEqual} {onMany} {onSliceAt} onMix={mixMany} />
  {:else}
  <div class="nd-look nd-turn" title="世界全体を回すか、視点を動かす。式の点は動かない">
    <select value={plane} onchange={pick} aria-label="世界を回す面・視点を動かす向き{behind.length > 0 ? '・奥行きにする座標・2 段目の透視' : ''}">
      <optgroup label="世界を回す">{#each planes as p (p.key)}<option value={p.key}>{p.name}{view.turn?.[p.key] ? ' ●' : ''}</option>{/each}</optgroup>
      <optgroup label="視点を動かす">{#each lines as p (p.key)}<option value={p.key}>視点 {p.name}{view.eye?.[p.key] ? ' ●' : ''}</option>{/each}</optgroup>
      {#if behind.length > 0}<optgroup label="奥行きにする座標（透視の向き）">{#each behind as k (k)}<option value="d{k}">奥行き {prettyName(coordName(k))}{k === depth ? ' ✓' : ''}</option>{/each}</optgroup>
        <optgroup label="2 段目の透視（1 段目の像をもう一度写す）"><option value="s">2 段目 なし{second === undefined ? ' ✓' : ''}</option>{#each behind.filter((k) => k !== depth) as k (k)}<option value="s{k}">2 段目 {prettyName(coordName(k))}{k === second ? ' ✓' : ''}</option>{/each}</optgroup>
        <optgroup label="奥行きの向き（見えない座標を混ぜる）">{#each hidden.slice(1) as k (k)}<option value="m{k}">向き {prettyName(coordName(k))}{view.mix?.at[k] ? ' ●' : ''}</option>{/each}</optgroup>
        <optgroup label="透視の強さ"><option value="k1">強さ 1 段目</option>{#if second !== undefined}<option value="k2">強さ 2 段目</option>{/if}</optgroup>
      {:else}<optgroup label="奥行きの向き"><option value="flip">向きを逆に{mixed ? ' ●' : ''}</option></optgroup>{/if}
    </select>
    {#if stage}
      {@const strength = stage === 1 ? strengthOf(view) : strength2Of(view)}
      <input type="range" min="0" max="100" step="1" value={strength} aria-label="{stage} 段目の透視の強さ" title={strength > 0 ? `視点までの距離 D = ${+lensDistance(strength, half).toPrecision(3)}` : '透視なし'} oninput={(e) => onStrength(stage, e.currentTarget.valueAsNumber)} />
      <output>{Math.round(strength)}%</output>
    {:else if mixing}
      {@const deg = view.mix?.at[mixing] ?? 0}
      <input type="range" min="-180" max="180" step="1" value={deg} aria-label="奥行きの向きに {prettyName(coordName(Number(mixing)))} を混ぜる角" title="0° なら混ぜない。90° なら {prettyName(coordName(Number(mixing)))} だけ。長さはいつも 1" oninput={(e) => setMix(Number(mixing), e.currentTarget.valueAsNumber)} />
      <output>{Math.round(deg)}°</output>
    {:else if eye}
      <input type="range" min={-half} max={half} step={half / 100} value={angle} aria-label="視点の位置" oninput={(e) => onEye({ ...view.eye, [eye]: e.currentTarget.valueAsNumber })} />
      <output>{+angle.toPrecision(3)}</output>
    {:else}
      <input type="range" min="-180" max="180" step="1" value={angle} aria-label="世界の回転角" oninput={(e) => { onPlane(plane); onTurn({ ...view.turn, [plane]: e.currentTarget.valueAsNumber }) }} />
      <output>{Math.round(angle)}°</output>
    {/if}
    <button class="tool" title="見ている {view.n} 本の軸を、画面の中で同じ長さに見せる" onclick={onEqual}>等長</button>
    {#if mixing}<button class="tool" title="もとの射影に戻す" aria-label="奥行きの向きをもとの射影に戻す" disabled={!view.mix} onclick={() => onMix(undefined)}>⟲</button>
    {:else}<button class="tool" title="世界の回転と視点を戻す" aria-label="世界の回転と視点を戻す" disabled={!turned} onclick={onHome}>⟲</button>{/if}
  </div>
  {#if lens}
    <ul class="nd-look nd-share" aria-label="軸ごとの、画面に見えている割合">
      {#each lines as a (a.key)}
        {@const s = axisShare(lens, Number(a.key))}
        <li title="{a.name} 軸の向き: 画面の中 {percent(s.shown)}%・奥行き {percent(s.depth ** 2)}%{s.depth ** 2 > 0.005 ? (s.depth > 0 ? '（正の側が手前）' : '（正の側が奥）') : ''}{(s.second ?? 0) ** 2 > 0.005 ? `・2 段目の奥行き ${percent(s.second! ** 2)}%` : ''}{s.rest > 0.005 ? `・どちらでもない ${percent(s.rest)}%` : ''}">
          <b>{a.name}</b><i style:--share={s.shown} style:color={ndAxisColor(Number(a.key))}></i>
        </li>
      {/each}
    </ul>
  {/if}
  {/if}
  {#if mixText}
    <!-- 欄のいちばん下に足すので、出入りしても、上の欄の位置は変わらない -->
    <p class="nd-look nd-mix" title="見えない座標の 1 次結合 d を奥行きにした射影。係数の 2 乗の和は 1。点の座標の値は変わらず、像の倍率だけが変わる"><span><b>奥行き {mixText}</b><small>像 = 画面の座標 × {factorText}</small></span>
      <button class="tool" onclick={() => onMix(undefined)} disabled={!view.mix}>もとの射影</button></p>
  {/if}
{/if}

<style>
  .nd-menu { position: fixed; top: 12px; right: 12px; z-index: 6 }
  button { font: inherit; color: var(--text); background: none; border: none; cursor: pointer }
  .arrow { width: 28px; height: 36px; padding: 0; border: 1px solid var(--border-strong); border-left: none; border-radius: 0 6px 6px 0; background: var(--panel); box-shadow: 0 2px 5px rgb(0 0 0 / 0.06) }
  .arrow:hover, .item:hover, .step:hover:not(:disabled), .selected { background: var(--hover) }
  .menu { position: absolute; top: 42px; right: 0; width: min(290px, calc(100vw - 24px)); max-height: calc(100dvh - 66px); overflow-y: auto; box-sizing: border-box; padding: 4px; border: 1px solid var(--border-strong); border-radius: 8px; background: var(--panel); box-shadow: 0 6px 28px rgb(0 0 0 / 0.2) }
  .line { display: flex; border-radius: 6px }
  .item { flex: 1; min-width: 0; display: flex; align-items: baseline; gap: 10px; min-height: 40px; padding: 8px; text-align: left }
  .item b { width: 30px; flex: none; font-size: 13px }
  .item span { font-size: 12px; color: var(--muted); overflow: hidden; text-overflow: ellipsis; white-space: nowrap }
  .range { display: flex; flex-wrap: wrap; align-items: center; margin-top: 4px; padding: 6px 4px 2px; border-top: 1px solid var(--border); font-size: 12px }
  .range span { width: 100%; padding: 0 4px 4px; color: var(--muted) }
  .range button { flex: 1; min-height: 34px; border-radius: 6px; color: var(--muted) }
  .range button.selected { color: var(--text); font-weight: 600 }
  .six { width: 100%; border-radius: 6px; font-size: 12px }
  .step { width: 36px; flex: none }
  .count { width: 52px; flex: none; margin: 4px 0; padding: 0 4px; font: inherit; font-size: 13px; color: var(--text); background: var(--panel); border: 1px solid var(--border); border-radius: 6px }
  .step:disabled { opacity: 0.35; cursor: default }
  p { margin: 4px 8px 6px; font-size: 12px; color: var(--muted) }
  .nd-look { position: fixed; top: 56px; right: 12px; z-index: 5; display: flex; align-items: center; border: 1px solid var(--border-strong); border-radius: 8px; overflow: hidden; background: var(--panel); font-size: 13px; font-weight: 600 }
  .nd-look .measure { padding: 8px 12px; color: var(--muted); font-weight: 600; border-right: 1px solid var(--border); touch-action: manipulation; user-select: none; -webkit-touch-callout: none }
  .nd-look .measure:last-child { border-right: 0 }
  .nd-look .measure.selected { color: var(--text) }
  .nd-look [role='radio'] { padding: 8px 12px; color: var(--muted); font-weight: 600 }
  .nd-look [role='radio'].selected { color: var(--text) }
  .nd-turn { top: 100px; gap: 6px; padding: 0 4px; height: 36px }
  .nd-turn select { font: inherit; color: var(--text); background: var(--panel); border: none; height: 30px; width: 92px }
  .nd-turn input { width: 104px }
  .nd-turn output { width: 40px; text-align: right; font-variant-numeric: tabular-nums }
  .nd-share { top: 144px; gap: 8px; margin: 0; padding: 4px 10px; list-style: none; font-size: 12px }
  .nd-share li { width: 24px; text-align: center }
  /* 薄い所も軸の色にする（画面に出ていない軸も、どの色の座標か分かる） */
  .nd-share i { display: block; height: 5px; border-radius: 2px; background: linear-gradient(currentColor, currentColor) 0 0 / calc(var(--share) * 100%) 100% no-repeat, color-mix(in srgb, currentColor 28%, transparent) }
  .nd-mix { top: 180px; gap: 6px; margin: 0; padding: 2px 4px 2px 10px; max-width: min(360px, calc(100vw - 24px)); box-sizing: border-box; font-variant-numeric: tabular-nums }
  .nd-mix span { min-width: 0 }
  .nd-mix b, .nd-mix small { display: block; overflow-wrap: anywhere }
  .nd-mix small { font-size: 12px; font-weight: 400; color: var(--muted) }
  .nd-mix .tool { flex: none }
  .tool { height: 32px; min-width: 32px; padding: 0 6px }
  .tool:disabled { opacity: 0.35; cursor: default }
  button:focus-visible { outline: 2px solid var(--ink); outline-offset: -2px }
</style>
