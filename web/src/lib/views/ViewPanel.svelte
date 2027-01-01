<script lang="ts">
  // 分野ごとの見方の、式の下の操作（文書 25 の FV0b）。計算エンジンの絵（item.scene）の部品だけから作るので、機能ごとに書くものは無い:
  //   コマの文 → ▶ と段の棒 → 小さなグラフ → 機能だけの欄（panels.ts の panel。音など）
  // 行の絵が届いた時から場所を取り、⚙ の下の端で消せる（ViewSettings.svelte。docs/ui-layout.md）。計算の結果で出入りする注の行・ボタンは、
  // この欄の下（ViewNotes.svelte。説明の欄の中）。▶ は画面だけで動かす
  import { playOnce } from '../playWords'
  import { wideNumbers } from '../kindReserve'
  import { onDestroy, untrack } from 'svelte'
  import EditableValue from '../EditableValue.svelte'
  import type { PlotItem } from '../types'
  import { keepTallest } from '../exactReserve'
  import { panelsOf, type ViewPanelProps } from './panels'
  import { frameCount, part, type SceneData } from './scene'
  import { playInterval, shortNumber } from './sceneGeometry'
  import { nearestFrame } from './graphShapes'
  import { holdHeight } from '../holdHeight'
  import { steadyHeight } from '../steadyHeight'
  import { GRAPH_LOG, PANEL_HIDDEN, SOUND_SHOWN } from './settings'
  import ViewGraph from './ViewGraph.svelte'

  let {
    item,
    onView,
    ask,
    field,
    onFrame,
    onCursor,
  }: ViewPanelProps & {
    /** ▶ のコマを変えた（図の絵は App が Viewer に渡す。計算し直さない） */
    onFrame: (k: number) => void
  } = $props()

  // item はスライダーのたびに書き換わるので、要る所だけを取り出す
  const scene = $derived<SceneData | null>(item.param ? null : (item.scene ?? null))
  const extras = $derived(panelsOf(item).filter((p) => p.panel && !p.above && (p.feature !== 'sound' || item.view?.[SOUND_SHOWN] === true)))
  const open = $derived(item.view?.[PANEL_HIDDEN] !== true)

  const count = $derived(scene ? frameCount(scene) : 0)
  const times = $derived(scene?.frames ? part(scene, scene.frames.times) : new Float32Array())
  /** ▶ と棒の初めのコマ（その前のコマは、ほかの行の ▶ に付いていくときだけ出る） */
  const lead = $derived(scene?.lead ?? 0)
  /** 今のコマ */
  const k = $derived(Math.min(Math.max(count - 1, 0), item.viewFrame ?? scene?.frames?.start ?? 0))
  const bound = $derived(item.fieldExprs?.viewFrame !== undefined)

  let playing = $state(false)
  let raf = 0
  function stop() {
    playing = false
    cancelAnimationFrame(raf)
  }
  /** 初めのコマから終わりのコマまで進める（終わりなら初めから）。もう一度押すと止める */
  function play() {
    if (playing) return stop()
    playing = true
    if (k >= count - 1 || k < lead) onFrame(lead)
    let from = k
    let t0 = performance.now()
    const step = (now: number) => {
      if (!playing) return
      // 途中でコマの数が変わったら、今の所から数え直す
      const every = playInterval(count - lead)
      const next = Math.min(count - 1, from + Math.floor((now - t0) / every))
      if (next > k) onFrame(next)
      else if (next < k) [from, t0] = [k, now]
      if (next >= count - 1) playing = false
      else raf = requestAnimationFrame(step)
    }
    raf = requestAnimationFrame(step)
  }
  onDestroy(stop)
  // 絵が消えた・行を隠した・式で決めるようにしたら止める（見えていない間は描き直さない）
  $effect(() => {
    if (count < 2 || !item.visible || bound || !open) stop()
  })

  // サンプルを開いたとき: 絵が届いたら 1 回だけ始める
  $effect(() => {
    if (!item.playFrames || !scene) return
    item.playFrames = undefined
    if (count > 1 && item.visible && open && !bound) untrack(play)
  })

  /** コマの文の、いちばん長いもの（見えない写しで高さを取る。▶ の間に行の高さが変わらないように） */
  const written = $derived((scene?.frames?.texts ?? []).reduce((a, b) => (b.length > a.length ? b : a), ''))
  /** 外積の図（文書 40 の EA5）は、つかんでいる間に数の桁が変わるので、数を長い形にした高さ */
  const longest = $derived(scene?.feature === 'exterior' || scene?.feature === 'complex_map' ? wideNumbers(written, true) : written)
  const logOf = (g: number): [boolean, boolean] => {
    const own = item.view?.[`${GRAPH_LOG}${g}`]
    const start = scene!.graphs[g].log
    return typeof own === 'string' ? [own.includes('x'), own.includes('y')] : [start[0], start[1]]
  }
  function setLog(g: number, log: [boolean, boolean]) {
    onView({ [`${GRAPH_LOG}${g}`]: `${log[0] ? 'x' : ''}${log[1] ? 'y' : ''}` })
  }
  const follow = (g: number): number | null => {
    const f = scene!.graphs[g].follow
    return f === 'frames' ? (count > 0 ? times[k] : null) : f
  }
</script>

{#snippet frames(scene: SceneData)}
  {#if longest}
    <!-- コマの文は、スライダーの値で数の桁と折り返しが変わる。下の ▶ とつまみが動かないように、文だけで高さを保つ -->
    <div use:steadyHeight={item.latex}>
      <p class="frame-text" use:holdHeight={scene.feature === 'complex_map' ? item.latex : ''}><span class="ghost" aria-hidden="true">{longest}</span><span>{scene.frames!.texts[k]}</span></p>
    </div>
  {/if}
  {#if count > 1}
    <div class="frames">
      <span class="name">{scene.frames!.name}</span>
      <input
        type="range"
        min={lead}
        max={count - 1}
        step="1"
        value={k}
        disabled={bound}
        title={bound ? '欄に式を書いています（欄に数を書くと式が外れます）' : undefined}
        aria-label="{scene.frames!.name}（{count - lead} コマ）"
        oninput={(e) => {
          stop()
          onFrame(e.currentTarget.valueAsNumber)
        }}
      />
      <span class="at">
        <EditableValue
          chars={6}
          value={Number(times[k].toPrecision(5))}
          label={scene.frames!.name}
          onChange={(v) => {
            stop()
            onFrame(lead + nearestFrame(times.subarray(lead), v))
          }}
          {...field('viewFrame')}
        />
      </span>
      <button
        type="button"
        class="play"
        class:on={playing}
        disabled={bound || !item.visible}
        onclick={play}
        aria-label={playing ? '止める' : `▶ ${scene.frames!.name}`}
        title={playOnce(playing, shortNumber(times[lead], 4), shortNumber(times[count - 1], 4))}>{playing ? '❚❚' : '▶'}</button
      >
    </div>
  {/if}
{/snippet}

{#if open && scene && !item.error}
  {#if scene.feature === 'set_algebra'}
    <!-- 商・イデアルの行は、⚙ の見せ方で ▶ の有無が変わる。一度取った高さを保ち、下の行を動かさない（文書 32 の BA6） -->
    <div class="kept" use:keepTallest={item.latex}>{@render frames(scene)}</div>
  {:else}
    <!-- コマが 1 つだけになる値では ▶ の段が消える。下の表のボタン（掃き出しの手順など）が動かないように、段の高さを保つ -->
    <div use:steadyHeight={item.latex}>{@render frames(scene)}</div>
  {/if}
  {#each scene.graphs as g, n (n)}
    {#if scene.feature === 'complex_map'}
      <!-- 速さが 0 になる向きのある写像では「縦 log」のボタンが出入りする（views/complex_map.rs） -->
      <div class="kept" use:keepTallest={item.latex}><ViewGraph {scene} graph={g} at={follow(n)} color={item.color} log={logOf(n)} onLog={(l) => setLog(n, l)} /></div>
    {:else}
      <ViewGraph {scene} graph={g} at={follow(n)} color={item.color} log={logOf(n)} onLog={(l) => setLog(n, l)} />
    {/if}
  {/each}
{/if}
{#each extras as p (p.feature)}
  {@const Panel = p.panel!}
  <Panel
    {item}
    {onView}
    {ask}
    {field}
    {onCursor}
    onFrame={(n: number) => {
      stop()
      if (!bound) onFrame(n)
    }}
  />
{/each}

<style>
  /* 中の余白も高さに数える */
  .kept {
    display: flow-root;
  }
  .frame-text {
    display: grid;
    margin: 4px 0 0;
    font-size: 12px;
    color: var(--muted);
    font-variant-numeric: tabular-nums;
  }
  .frame-text > span {
    grid-area: 1 / 1;
  }
  .ghost {
    visibility: hidden;
  }
  .frames {
    display: grid;
    grid-template-columns: auto 1fr auto auto;
    align-items: center;
    gap: 6px;
    margin-top: 4px;
  }
  .frames input[type='range'] {
    width: 100%;
    min-width: 0;
  }
  .name {
    font-size: 13px;
  }
  .at {
    font: 12px var(--mono);
    color: var(--muted);
  }
  .play {
    width: 26px;
    height: 22px;
    padding: 0;
    border: 1px solid var(--border-strong);
    border-radius: 5px;
    background: var(--bg);
    color: var(--muted);
    font-size: 10px;
    cursor: pointer;
  }
  .play.on {
    background: #2d70b3;
    border-color: #2d70b3;
    color: #fff;
  }
  .play:disabled {
    opacity: 0.45;
    cursor: default;
  }
</style>
