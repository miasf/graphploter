<script lang="ts">
  // 分野ごとの見方の、注の行・凡例・ボタン（文書 25 の FV0b）。計算の結果で出入りするので、式の下の説明の欄（ExpressionItem の .status）の中に置く:
  // ▶ と小さなグラフ（ViewPanel.svelte）より下なので、出入りしても押す所は動かない（docs/ui-layout.md）。
  // 誤りのときは、誤りの文の下にボタンだけを出す（「u(x,0) = … を足す」など。Scene.problem）
  // 注の中の `$…$` は数式（代表点の一般項 ζ_k = …・任意の選び方の範囲。文書 28）。長い式は、行の高さを変えずに横へ送る
  import { convertLatexToMarkup } from 'mathlive'
  import 'mathlive/static.css'
  import { IMAGE_ON } from '../imagePane'
  import { holdHeight } from '../holdHeight'
  import { steadyHeight } from '../steadyHeight'
  import type { PlotItem } from '../types'
  import type { SceneAction } from './scene'
  import { edgeNoteGhost, closedNoteGhost, exteriorNoteGhost, mixNoteGhost } from '../kindReserve'
  import ChoiceBar from './ChoiceBar.svelte'
  import Scripts from '../Scripts.svelte'
  import { definedElsewhere, isRuleAction } from './choiceRule'
  import { inPathTable } from './approachPaths'
  import { isExpansionToggle } from './histories'
  import { isGermAction } from './germRow.ts'
  import { motionNoteGhost } from './motionRow'
  import { cellCss, cssOf, rgbOf, roleColor } from './sceneColors'

  /** held: 値の行の場所が、この下に取ってあるか（スライダーを使う行） */
  let { item, held = false, onAction }: { item: PlotItem; held?: boolean; onAction: (a: SceneAction) => void } = $props()
  const scene = $derived(item.param ? null : (item.scene ?? null))
  /** 選んだ元の行の「取り方」のボタンは、今どれかが分かる並びにまとめて出す（ChoiceBar） */
  const rules = $derived(scene?.feature === 'choice' ? scene.actions.filter(isRuleAction) : [])
  const actions = $derived((scene?.actions ?? []).filter((a) => !('zoom' in a) && !isGermAction(a) && !rules.includes(a) && !(isExpansionToggle(a) && !item.error)))
  /**
   * 「図に合わせて拡大」（計算エンジンは、図が表示範囲より小さすぎるときだけ付ける）。押すと図が小さくなくなって届かなくなるので、
   * 押した行では、同じ場所・同じ幅のボタンを「元の範囲に戻す」にして残す（下の部品が動かないように。docs/ui-layout.md）
   */
  const zoom = $derived.by((): { action: SceneAction | null; back: boolean } | null => {
    const found = scene?.actions.find((a) => 'zoom' in a) ?? (item.near ? { label: '', zoom: item.near.at } : null)
    if (item.zoomed?.back) return { action: { label: '元の範囲に戻す', zoom: [0, 0, 0, 0] }, back: true }
    return found || ((scene || item.zoomed?.note) && item.zoomed) ? { action: found, back: false } : null
  })

  /** 小さすぎて見えない・表示範囲から遠い図形の文。寄った後も、下のボタンが動かないように同じ文を残す */
  const nearText = $derived(item.param || item.error ? undefined : (item.near?.text ?? item.zoomed?.note))

  /** 注を、地の文と数式に分ける（読めない LaTeX は文字のまま） */
  function pieces(text: string): { text: string; markup: string }[] {
    if (!text.includes('$')) return [{ text, markup: '' }]
    return text.split('$').map((t, k) => {
      if (k % 2 === 0) return { text: t, markup: '' }
      try {
        return { text: t, markup: convertLatexToMarkup(t, { defaultMode: 'inline-math' }) }
      } catch {
        return { text: t, markup: '' }
      }
    }).filter((p) => p.text !== '')
  }

  /** 条件で写像を決める行（使うだけの行は、説明が 1 行に収まるので、高さを取らない） */
  const conditionRow = $derived(scene?.feature === 'condition_maps' && !!item.def)
  /** スライダーを使うストークスの等式の行（文書 39 の WF3）: 値の桁・理由の文が変わっても、注の高さを変えない */
  const edgeRow = $derived(scene?.feature === 'forms' && item.usedParams.length > 0)

  /** 外積の図の行（文書 40 の EA5）: つかんでいる間に、数の桁で注の高さを変えない */
  const wedgeRow = $derived(scene?.feature === 'exterior')

  /** 行列の混ぜ方・スライダー 2 つの平面・成分の格子の行: 値の桁で注の高さを変えない */
  const mixRow = $derived((scene?.feature === 'tensor_picture' || (scene?.feature === 'subspaces' && /の混ぜ方（|の成分の格子（/.test(item.kind ?? ''))) && item.usedParams.length > 0)

  /** 閉形式・完全形式の行（文書 39 の WF8）は、輪を動かすと注の長さが変わる。
   * 展開の行（core/src/views/expansion.rs・truth_forms.rs・complex_map.rs）は、見せるものと項の番号で文の長さが変わる。
   * スライダーを使う空間の行（文書 37 の LN5）は、次元が変わると基底・直和の注が増減する。式を書き換えたら忘れる */
  const heldRow = $derived(conditionRow ? 'condition' : ((scene?.feature === 'subspaces' || scene?.feature === 'groups' || scene?.feature === 'tensor_picture') && item.usedParams.length > 0) || edgeRow || wedgeRow || scene?.feature === 'closed_forms' || scene?.feature === 'expansion' || scene?.feature === 'truth_forms' || scene?.feature === 'motion' || scene?.feature === 'complex_map' ? item.latex : '')

  /** 凡例: 名前の付いた層と、番号の色の名前 */
  const legend = $derived.by(() => {
    if (!scene) return []
    const row = rgbOf(item.color)
    // 薄い役目も、凡例では地の色に寄せすぎない（白と混ぜた色のまま）
    const css = (role: Parameters<typeof roleColor>[0], tone: number) => cssOf(roleColor(role, tone, row, [0.97, 0.97, 0.96]))
    const seen = new Set<string>()
    const out: { name: string; css: string; dot: boolean; wheel?: boolean }[] = []
    for (const [list, dot] of [[scene.lines, false], [scene.points, true], [scene.fills, true]] as const) {
      for (const l of list) {
        if (!l.name || seen.has(l.name)) continue
        seen.add(l.name)
        out.push({ name: l.name, css: l.values ? '' : css(l.role, l.tone), dot, wheel: !!l.values && l.palette === 'phase' })
      }
    }
    scene.cells?.labels.forEach((name, c) => name && scene.cells!.kind !== 'value' && out.push({ name, css: cellCss(scene.cells!, c), dot: true }))
    return out
  })
</script>

<!-- 条件で決める写像（文書 36 の RG5）は、条件を足すボタンが注の行に替わるので、前に出た高さを保つ（下の行が動かない） -->
<div use:holdHeight={heldRow} class:condition={scene?.feature === 'condition_maps'} class:reserve={conditionRow && item.usedParams.length > 0}>
{#if nearText}
  <!-- 自分で範囲を変えて見えるようになった後は、場所だけを残す -->
  <p class="note" class:gone={!item.near && !item.zoomed?.back}>{nearText}</p>
{/if}
{#if scene || (zoom && !item.param && !item.error)}
  {#if scene && !item.error}
    <!-- 注の行数・凡例の段の数は、スライダーの値で変わる。下のボタンが動かないように、注だけで高さを保つ -->
    <div class="notes" use:steadyHeight={`${item.param ? item.param.name : item.latex}|${!!item.showSettings}`}>
    {#each scene.notes.filter((n) => !(item.multiLimit && inPathTable(n))) as note, n (n)}
      {@const parts = pieces(note)}
      {@const ghost = edgeRow ? edgeNoteGhost(note) : wedgeRow ? exteriorNoteGhost(note) : scene.feature === 'closed_forms' && item.usedParams.length > 0 ? closedNoteGhost(note) : mixRow ? mixNoteGhost(note) : scene.feature === 'motion' ? motionNoteGhost(note) : undefined}
      <!-- 定数の残った値 = −2c（性質だけで決めた写像。文書 35 の DT3）は、値の行と同じ高さ・右寄せ（c のスライダーを足すと、値の行に替わる） -->
      {@const answer = (scene.feature === 'axioms' && note.startsWith('$=')) || (scene.feature === 'condition_maps' && note.startsWith('$\\{'))}
      <p class="note" class:formula={!answer && parts.length === 1 && parts[0].markup !== ''} class:answer class:over={answer && held && scene.feature === 'condition_maps'} class:edge={ghost !== undefined}>
        {#if ghost}<span class="edge-ghost" aria-hidden="true">{ghost}</span><span><Scripts text={note} /></span>{:else}{#each parts as p, k (k)}{#if p.markup}<span class="math" role="math" aria-label={p.text}>{@html p.markup}</span>{:else}<Scripts text={p.text} />{/if}{/each}{/if}
      </p>
    {/each}
    {#if legend.length > 0}
      <p class="note legend" aria-label="凡例">
        {#each legend as l (l.name)}
          <span class="key"><i class:dot={l.dot && !l.wheel} class:ramp={!l.css && !l.wheel} class:wheel={l.wheel} style:background={l.css || null}></i><Scripts text={l.name} />{#if l.wheel}<small>0・π/2・π・3π/2 の順に赤・黄緑・水色・紫</small>{/if}</span>
        {/each}
      </p>
    {/if}
    </div>
  {/if}
  {#if rules.length > 0}
    <ChoiceBar {item} defined={definedElsewhere(rules)} plane={!definedElsewhere(rules) && !rules.some((a) => a.label === '真ん中')} onView={(v) => { for (const [k, x] of Object.entries(v)) onAction({ label: '', set: [k, String(x)] }) }} />
  {/if}
  {#if actions.length > 0 || zoom}
    <p class="actions">
      {#each actions as a, n (n)}
        <!-- 押した瞬間に入力欄からフォーカスが外れると配置が動いて押せなくなるので、フォーカスは動かさない（誤りのボタンと同じ） -->
        <button type="button" class="action" disabled={'set' in a && a.set[0] === IMAGE_ON && item.view?.[IMAGE_ON] === true} onmousedown={(e) => e.preventDefault()} onclick={() => onAction(a)}>{a.label}</button>
      {/each}
      <!-- スライダーの値で出入りするので、ほかのボタンの後ろに（前に置くと、ほかのボタンが押しのけられる） -->
      {#if zoom}
        <button type="button" class="action zoom" disabled={!zoom.action} onmousedown={(e) => e.preventDefault()} onclick={() => zoom.action && onAction(zoom.action)}>
          {zoom.back ? '元の範囲に戻す' : item.near?.text.startsWith('図は') ? '図のある所へ移る' : '図に合わせて拡大'}
        </button>
      {/if}
    </p>
  {/if}
{/if}
</div>

<style>
  .notes {
    /* 中の余白も高さに入れる */
    display: flow-root;
  }
  /* 見えない写しを同じ場所に重ね、長いほうの高さにする */
  .note.gone {
    visibility: hidden;
  }
  .note.edge {
    position: relative;
    display: grid;
  }
  .note.edge > span {
    grid-area: 1 / 1;
  }
  .edge-ghost {
    visibility: hidden;
  }
  /* 注の行（式の入った 1 行）に替わっても、同じ高さ */
  .condition .actions {
    margin-top: 12px;
  }
  .condition .answer {
    height: 21px;
    line-height: 21px;
  }
  /* 値の行のために取ってある場所の上に出す（場所を 2 つ取らない） */
  .condition .answer.over {
    position: relative;
    top: 2px;
    height: 0;
    margin: 0;
    overflow: visible;
  }
  .reserve {
    min-height: 84px;
  }
  .note {
    margin: 2px 0 0;
    font-size: 12px;
    color: var(--muted);
    font-variant-numeric: tabular-nums;
  }
  .formula {
    /* 横に送る棒の場所は、いつも取っておく（式が長くなっても・短くなっても、行の高さが変わらない） */
    overflow-x: scroll;
    overflow-y: hidden;
    padding: 3px 0;
    font-size: 15px;
    color: var(--text);
    white-space: nowrap;
  }
  .answer {
    height: 25px;
    line-height: 25px;
    overflow-x: auto;
    overflow-y: hidden;
    scrollbar-width: none;
    font-size: 15px;
    color: var(--text);
    text-align: right;
    white-space: nowrap;
  }
  .formula::-webkit-scrollbar {
    height: 7px;
  }
  .formula::-webkit-scrollbar-thumb {
    border-radius: 4px;
    background: color-mix(in srgb, var(--muted) 45%, transparent);
  }
  .key i.wheel {
    background: linear-gradient(90deg, #e02929, #85e029, #29e0e0, #8529e0, #e02929);
  }
  .key small {
    margin-left: 4px;
    font-size: 11px;
  }
  .legend {
    display: flex;
    flex-wrap: wrap;
    gap: 2px 12px;
  }
  .key {
    display: inline-flex;
    align-items: center;
    gap: 4px;
  }
  .key i {
    width: 14px;
    height: 3px;
    border-radius: 2px;
  }
  .key i.dot {
    width: 9px;
    height: 9px;
  }
  .key i.ramp {
    background: linear-gradient(90deg, #1f4df2, #808080, #eb1a1a);
  }
  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin: 6px 0 0;
  }
  .action {
    padding: 4px 10px;
    border: 1px solid #2d70b3;
    border-radius: 999px;
    background: none;
    color: #2d70b3;
    font-size: 13px;
    cursor: pointer;
  }
  .zoom {
    min-width: 11em;
  }
  .action:disabled {
    opacity: 0.5;
    cursor: default;
  }
</style>
