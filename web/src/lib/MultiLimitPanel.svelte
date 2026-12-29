<script lang="ts">
  // 多変数の極限の結果（文書 2 docs/plan-analysis.md の X0・X1）。結論・違う値の 2 本の経路の式と値・極座標の図（X1。折りたたみ）・経路の一覧（折りたたみ）。
  // 言葉は 2.3 の表だけを使う（数値だけでは「存在します」とは言わない。multiLimitText.ts）。
  // 厳密値の道が示したら（文書 8 の LM3）、結論を「（証明つき）」にする
  import * as THREE from 'three'
  import { untrack } from 'svelte'
  import type { ExactState, MultiLimitResult } from './types'
  import { approachText, multiLimitProof, multiLimitSummary, pathValueText, withOwnPaths } from './multiLimitText'
  import { colormapColor } from './valueColor'
  import { keptLook } from './rowLooks.svelte'
  import MultiLimitRadial from './MultiLimitRadial.svelte'

  let {
    result,
    body = null,
    exact = null,
    ownDiffer = false,
    ownPaths = false,
  }: {
    result: MultiLimitResult
    /** lim の後に書いた式（数式の表示。書けなければ null で f と出す） */
    body?: string | null
    /** 行の厳密値（文書 8 の LM3。見つかった・存在しないなら証明つき） */
    exact?: ExactState | null
    /** 自分で置いた経路（⚙。issue 127）で、値の違う 2 本か振動が見つかった */
    ownDiffer?: boolean
    /** 自分の経路を置いたか（図には、その経路だけを描く） */
    ownPaths?: boolean
  } = $props()

  const proof = $derived(multiLimitProof(exact))
  const summary = $derived(withOwnPaths(multiLimitSummary(result, proof), ownDiffer))
  /**
   * 経路の一覧に出す結果。続けて変わる間（近づく先のスライダーの ▶・ドラッグ）は 0.2 秒に 1 回だけ書き換える
   * （72 行の文を毎回並べ直すと、一覧を開いたままの ▶ で 1 コマが 36 ms ほどに延びた）。結論の文はすぐ変わる
   */
  let listed = $state.raw(untrack(() => result))
  let latest = untrack(() => result)
  let timer = 0
  $effect(() => {
    latest = result
    if (timer === 0) {
      timer = window.setTimeout(() => {
        timer = 0
        listed = latest
      }, 200)
    }
  })
  $effect(() => () => window.clearTimeout(timer))
  /** 経路の線の色（Viewer の setMultiPaths と同じ: 有限の値の最小値が紫、大きい値が黄。値が無ければ灰色） */
  const colors = $derived.by(() => {
    const values = listed.paths.map((p) => (p.state.kind === 'finite' ? p.state.value : NaN))
    const finite = values.filter(Number.isFinite)
    const lo = Math.min(...finite)
    const hi = Math.max(...finite)
    const tmp = new THREE.Color()
    const gray = new THREE.Color(0x888888)
    return values.map((v) => (Number.isFinite(v) ? `#${colormapColor(hi > lo ? (v - lo) / (hi - lo) : 0.5, 'viridis', gray, tmp).getHexString()}` : '#888888'))
  })
  const counted = $derived(result.paths.filter((p) => p.state.kind !== 'undefined').length)
  /** 極座標の図を開いているか（閉じている間は描かない。▶ の間の手間を増やさない） */
  const radialOpen = keptLook('multi.radial', false)
  const pathsOpen = keptLook('multi.paths', false)
</script>

<div class="multi-limit" aria-label="多変数の極限の数値判定" aria-live="polite">
  <p class="head">
    <span class="formula">lim<sub>{approachText(result)}</sub></span>
    {#if body}<span class="body">{@html body}</span>{:else}<span class="formula">f({result.vars.join(', ')})</span>{/if}
  </p>
  <p class="headline" class:exists={summary.exists}>{summary.headline}</p>
  {#if summary.reason}
    <p class="reason">{summary.reason}</p>
  {/if}
  {#each summary.notes as note (note)}
    <p class="hint">{note}</p>
  {/each}
  {#if result.radial}
    <details class="radial" bind:open={radialOpen.value}>
      <summary>極座標の図（円の上の差）</summary>
      {#if radialOpen.value}<MultiLimitRadial radial={result.radial} />{/if}
    </details>
  {/if}
  {#if result.paths.length > 0}
    <details class="paths" bind:open={pathsOpen.value}>
      <summary>調べた経路（{counted} 本）</summary>
      <ul>
        {#each listed.paths as path, i (i)}
          <li class:picked={(listed.verdict === 'differ' && (i === listed.a || i === listed.b)) || (listed.verdict === 'oscillates' && i === listed.a)}>
            <i class="key" style:--key={colors[i]} aria-hidden="true"></i>
            <span class="text">{path.text}</span>
            <span class="value">{pathValueText(path.state)}</span>
          </li>
        {/each}
      </ul>
      <p class="hint">{ownPaths ? '図には、この一覧の経路でなく、自分で置いた経路だけを描いています' : '図の線は、経路に沿った値で色分けしています（小さい値が紫、大きい値が黄。値の無い経路は灰色）'}</p>
    </details>
  {/if}
  <p class="hint">{#if proof}厳密な判定と{/if}数値判定（経路ごとに 1 変数の極限{#if result.radial}・円の上の差の最大{/if}）</p>
</div>

<style>
  .multi-limit {
    margin-top: 4px;
    font-size: 12px;
    display: grid;
    gap: 2px;
  }
  .multi-limit p {
    margin: 0;
  }
  .head {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px;
  }
  .formula {
    font-family: var(--mono);
  }
  .body {
    font-family: initial;
    font-size: 15px;
  }
  .headline {
    font-weight: 600;
  }
  .reason {
    overflow-wrap: anywhere;
  }
  .hint {
    font-size: 11px;
    color: var(--muted);
  }
  .paths summary,
  .radial summary {
    cursor: pointer;
    color: var(--accent);
  }
  .paths ul {
    margin: 4px 0;
    padding: 0;
    list-style: none;
    display: grid;
    gap: 1px;
    max-height: 14em;
    overflow-y: auto;
  }
  .paths li {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .paths li.picked {
    font-weight: 600;
  }
  .key {
    flex: none;
    width: 14px;
    border-top: 3px solid var(--key, currentColor);
  }
  .text {
    flex: 1 1 auto;
    min-width: 0;
    overflow-wrap: anywhere;
  }
  .value {
    flex: none;
    color: var(--muted);
    font-family: var(--mono);
  }
</style>
