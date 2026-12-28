"""検算の表を計算エンジンに流して、答えと突き合わせる。

    cargo build --profile fasttest --example qa_rows     （core/ で）
    python3 scripts/qa7/generate.py > 表.tsv
    python3 scripts/qa7/run.py 表.tsv [結果.tsv]

答えの書き方: 真・偽／`~数`（値。複素数は `~a,b`）／`無`（値が無い）。
分け方: 合・違（逆の真偽・違う値）・不明（決められないと言う）・読めない（誤りの文）・別物（真偽でも値でもない図の種類の文）・止（時間切れ）・落
"""

import collections
import concurrent.futures as cf
import os
import pathlib
import re
import select
import subprocess
import sys

HERE = pathlib.Path(__file__).resolve().parent
EXE = HERE.parents[1] / "target/fasttest/examples/qa_rows"
LIMIT = float(os.environ.get("QA_LIMIT", 12))  # 1 行の上限（秒）


def work(jobs):
    """1 つのプロセスに順に流す。止まる・落ちる行があれば、次の行から起こし直す"""
    out = {}
    while jobs:
        p = subprocess.Popen([EXE], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL)
        while jobs:
            try:
                ident, text = jobs.popleft()  # 空いたプロセスが次の行を取る
            except IndexError:
                break
            try:
                p.stdin.write(f"{ident}\t{text}\n".encode())
                p.stdin.flush()
            except BrokenPipeError:
                out[ident] = ["落ちた"]
                break
            if not select.select([p.stdout], [], [], LIMIT)[0]:
                out[ident] = ["止まった"]
                break
            line = p.stdout.readline().decode()
            if not line:
                out[ident] = ["落ちた"]
                break
            out[ident] = line.rstrip("\n").split("\t")[1:]
        p.kill()
        p.wait()
    return out


def numbers(cell):
    try:
        return [float(v) for v in cell.split(",")] if cell else None
    except ValueError:
        return None


def judge(want, got):
    if got[0] in ("止まった", "落ちた"):
        return {"止まった": "止", "落ちた": "落"}[got[0]]
    kind, state, latex, approx, value = got[:5]
    if state == "落ちた":
        return "落"
    if want in ("真", "偽"):
        for word, head in (("真", "^成り立つ（真）"), ("偽", "^成り立たない（偽）|^いつでも成り立つ式ではありません（偽）|としては偽")):
            if re.search(head, kind):
                return "合" if word == want else "違"
        if kind.startswith("誤り"):
            return "読めない"
        return "不明" if re.search("決め|決ま|判定|確かめ|分かりません", kind) else "別物"
    found = [v for v in (numbers(approx) if state.startswith(("見つかった", "推定")) else None, numbers(value)) if v]
    found = [v for v in found if all(abs(x) < 1e300 for x in v)]  # NaN・無限大は値でない
    if want == "？":
        return "不明"
    if want == "無":
        return "違" if found else "合"
    w = [float(v) for v in want[1:].split(",")] + [0.0]
    if not found:
        return "読めない" if kind.startswith("誤り") else "不明"
    for v in found:
        v = v + [0.0]
        if any(abs(v[i] - w[i]) > 1e-6 * (1 + abs(w[i])) for i in (0, 1)):
            return "違"
    return "合"


def main():
    table = [l.rstrip("\n").split("\t") for l in open(sys.argv[1]) if l.strip() and not l.startswith("#")]
    texts = dict(l.rstrip("\n").split("\t", 1) for l in subprocess.run(
        ["node", HERE / "convert.mjs", sys.argv[1]], capture_output=True, text=True, check=True).stdout.splitlines())
    jobs = [(r[0], texts[r[0]]) for r in table if not texts[r[0]].startswith("!")]
    jobs = collections.deque(jobs)
    got = {i: ["誤り: 変換 " + t, "", "", "", "", "0"] for i, t in texts.items() if t.startswith("!")}
    with cf.ThreadPoolExecutor(4) as pool:
        for part in pool.map(work, [jobs] * 4):
            got.update(part)
    count = collections.defaultdict(collections.Counter)
    with open(sys.argv[2] if len(sys.argv) > 2 else "/dev/null", "w") as f:
        for r in table:
            g = got[r[0]]
            v = judge(r[3], g)
            count[r[1]][v] += 1
            print(v, r[0], r[1], r[2], r[3], texts[r[0]], *g, sep="\t", file=f)
    names = ["合", "違", "不明", "読めない", "別物", "止", "落"]
    print("分野", *names, sep="\t")
    for k, c in sorted(count.items()):
        print(k, *[c[n] or "" for n in names], sep="\t")
    total = sum(count.values(), collections.Counter())
    print("合計", *[total[n] for n in names], sep="\t")


if __name__ == "__main__":
    main()
