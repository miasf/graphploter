// PreToolUse（Bash）のフック: ヒアドキュメントの中に「\ ＋ 英字」（LaTeX の \sqrt・\frac、正規表現の \d など）があれば止める。
// この環境（Windows の Git Bash 経由）では、ヒアドキュメントの中のバックスラッシュが減って、
// 書いたスクリプトや文書が壊れることが何度もあった（2026-12 の作業で繰り返し起きた）。
// 止めたときは、Write ツールでファイルに書いてから実行するように返す。
let input = ''
process.stdin.setEncoding('utf8')
process.stdin.on('data', (chunk) => { input += chunk })
process.stdin.on('end', () => {
  let command = ''
  try {
    command = JSON.parse(input)?.tool_input?.command ?? ''
  } catch {
    process.exit(0)
  }
  // `<<` の後ろ（ヒアドキュメントの本文の側）だけを見る。`<<` の前の printf '\n' などは止めない
  const at = command.indexOf('<<')
  if (at < 0) process.exit(0)
  const after = command.slice(at + 2)
  const hit = after.match(/\\[A-Za-z]+/)
  if (!hit) process.exit(0)
  const reason =
    `この環境のヒアドキュメントではバックスラッシュが減る（見つけたもの: ${hit[0]}）。` +
    'Write ツールでファイルに書いてから実行する（スクラッチパッドに .py・.cjs などで置き、そのファイルを node・python に渡す）。'
  process.stdout.write(JSON.stringify({
    hookSpecificOutput: {
      hookEventName: 'PreToolUse',
      permissionDecision: 'deny',
      permissionDecisionReason: reason,
    },
  }))
  process.exit(0)
})
