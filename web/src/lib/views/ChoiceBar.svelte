<script lang="ts">
  // 選んだ元（代表点）の行の「点の取り方」（文書 28 の 2.3）: 1 つだけ選べるボタンの並び。今の取り方を塗って示し、下に 1 行で言う。
  // ボタンの場所と幅は、どれを選んでも変わらない（「ほか」の幅も決めてある。docs/ui-layout.md）
  import type { PlotItem } from '../types'
  import { chooseRule, currentRule, DEFINED_NOW, MAIN_RULES, OTHER_RULES, ruleNow } from './choiceRule'

  /** defined: 別の行の式で決まっている（「自分で決める」を塗り、ほかは薄くして押せなくする。並びと幅は同じ） */
  let { item, plane, defined, onView }: { item: PlotItem; plane: boolean; defined: boolean; onView: (v: Record<string, string | number>) => void } = $props()

  const now = $derived(defined ? MAIN_RULES.find((r) => r.key === 'own')! : currentRule(item))
  /** 番号つき（小区間ごと）の点か */
  const numbered = $derived(/_\{?[a-z]\}?\s*\\in(?![A-Za-z])/.test(item.latex))
  const other = $derived(OTHER_RULES.some((r) => r.key === now.key))
  /** 平面・空間の集合で使えない取り方 */
  const off = (key: string) => (defined && key !== 'own') || plane && ['middle', 'share', 'rational', 'irrational'].includes(key)
</script>

<div class="bar" role="group" aria-label="点の取り方">
  <span class="title">点の取り方</span>
  {#each MAIN_RULES as r (r.key)}
    <!-- 押した瞬間に入力欄からフォーカスが外れると配置が動くので、フォーカスは動かさない（ViewNotes と同じ） -->
    <button type="button" class="rule" aria-pressed={now.key === r.key} disabled={off(r.key)} onmousedown={(e) => e.preventDefault()} onclick={() => onView(chooseRule(item, r.key))}>{r.label}</button>
  {/each}
  <select class="rule" class:on={other} disabled={defined} aria-label="ほかの取り方" value={other ? now.key : ''} onchange={(e) => onView(chooseRule(item, e.currentTarget.value))}>
    <option value="" disabled>ほか</option>
    {#each OTHER_RULES as r (r.key)}
      <option value={r.key} disabled={off(r.key)}>{r.label}</option>
    {/each}
  </select>
</div>
<p class="now" aria-live="polite">{defined ? DEFINED_NOW : ruleNow(item, numbered)}</p>

<style>
  .bar {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
    margin: 6px 0 0;
  }
  .title {
    flex: 1 0 100%;
    font-size: 12px;
    color: var(--muted);
  }
  .rule {
    padding: 4px 10px;
    border: 1px solid var(--accent);
    border-radius: 999px;
    background: none;
    color: var(--accent);
    font-size: 13px;
    cursor: pointer;
  }
  select.rule {
    width: 8.5em;
  }
  select.rule option {
    background: var(--panel);
    color: var(--text);
  }
  .rule[aria-pressed='true'],
  .rule.on {
    background: var(--accent);
    color: #fff;
  }
  .rule:disabled {
    opacity: 0.5;
    cursor: default;
  }
  .now {
    margin: 4px 0 0;
    font-size: 12px;
    color: var(--text);
  }
</style>
