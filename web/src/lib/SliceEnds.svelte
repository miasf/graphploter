<script lang="ts">
  // 断面の値の範囲（断面のスライダーの両端）。数を押して書き換える。次元の設定と、射影と断面の札で同じもの。
  // 範囲にできない組（左右が逆・同じ値・数でない）は、真ん中にわけを出し、範囲は前のまま。行の高さはいつも同じ
  import EditableValue from './EditableValue.svelte'
  import { prettyName } from './params'
  import type { SliceEndsHost } from './sliceRange'

  interface Props {
    host: SliceEndsHost
    /** 出す両端（切る向きを変えた札など、範囲そのものでないとき）。あれば書き換えられない */
    shown?: readonly [number, number] | null
    /** 欄の幅（文字数） */
    chars?: number
  }
  let { host, shown = null, chars = 9 }: Props = $props()
  /** 数として読めない欄のわけ */
  let unread = $state(['', ''])
  const lines = $derived([0, 1].map((k) => host.fields.of(`sliceRange.${k}`)))
  const failed = $derived(lines.map((f) => (!f.state || !('error' in f.state) ? '' : f.state.missing.length > 0 ? `${f.state.missing.map(prettyName).join(', ')} が未定義です` : f.state.error)).find((e) => e) ?? '')
  const note = $derived(shown ? '' : unread.find((e) => e) || failed || host.note)
</script>

{#snippet end(k: 0 | 1)}
  <EditableValue
    value={(shown ?? host.range)[k]}
    {chars}
    format={shown ? (v) => String(+v.toPrecision(3)) : undefined}
    disabled={!!shown}
    label={k === 0 ? '断面の値の範囲の最小' : '断面の値の範囲の最大'}
    onChange={(v) => host.onEnd(k, v)}
    onProblem={(why) => {
      unread[k] = why
      // 今と同じ値へ打ち直したときは onEnd が来ないので、前の数のわけをここで消す
      if (!why) host.onDone()
    }}
    expr={shown ? undefined : lines[k].expr}
    onExpr={lines[k].onExpr}
    exprState={lines[k].state}
  />
{/snippet}

<div
  class="ends"
  onfocusout={() => {
    unread = ['', '']
    host.onDone()
  }}
>
  {@render end(0)}
  <span class="say" class:bad={note !== ''} role="status" title={note ? `${note}。前の範囲のままです` : undefined}>{note}</span>
  {@render end(1)}
</div>

<style>
  .ends {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 4px;
    min-width: 0;
    height: 100%;
    flex: 1;
    font: 12px var(--mono);
    color: var(--muted);
  }
  .say {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    font-family: inherit;
    font-size: 11px;
    text-align: center;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .say.bad {
    color: var(--error);
  }
</style>
