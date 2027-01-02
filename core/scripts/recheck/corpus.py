#!/usr/bin/env python3
r"""サンプルと答えの表（core/tests/data）の行から、値を答える行を集めて流し、`expr.py` の別の計算と比べる。

    cd web && node --experimental-strip-types --no-warnings scripts/sample-rows.mjs S.tsv --all
    node --experimental-strip-types --no-warnings core/scripts/rows/tables.mjs T.tsv
    python3 core/scripts/recheck/corpus.py S.tsv T.tsv --out 結果.tsv

- 値の行: 等号・不等号・論理の記号の無い行。等式の行（A = B）は、A だけ・B だけの行に分けて流す（真偽の段を通らない値になる）
- 組ごとに種類（積分・級数・極限・微分・行列・確率・数え上げ・関数の値）を付けて数える
- 判定: 合・違・無（エンジンが値を出し、検算では値が無い）・未（検算で決められない）・読（検算の読み手が読めない）・答（エンジンが値を出さない）
"""
import argparse, collections, json, multiprocessing, os, re, signal, subprocess, sys
import mpmath as mp

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
import expr
import check_calculus as cc

LOGIC = re.compile(r"[⇒⇔∈∉∀∃∧∨¬∼⊂⊆∪∩∣⦃≡≈⟂]|@(forall|exists|unique|converges)")
KINDS = [("確率", r"@prob|E\[|V\[|∼"), ("積分", r"@int|@lebint"), ("極限", r"@lim|@mlim"), ("級数・和・積", r"@sum|@prod"), ("微分", r"@diff|'"),
         ("行列", r"⟦|@det|@rank"), ("数え上げ", r"nCr|nPr|!|gcd|lcm|mod"), ("関数の値", r"")]


def kind(row):
    return next(k for k, p in KINDS if re.search(p, row))


def split(row):
    """いちばん外の = で分ける（無ければ 1 つ）"""
    depth, parts, at = 0, [], 0
    for i, c in enumerate(row):
        if c in "([⟦{⟨":
            depth += 1
        elif c in ")]⟧}⟩":
            depth -= 1
        elif depth == 0 and c in "<>≠;,":
            return []
        elif depth == 0 and c == "=":
            if row[i - 1] in "<>:" or row[i + 1:i + 2] == ">":
                return []
            parts.append(row[at:i])
            at = i + 1
    parts.append(row[at:])
    return [p.strip() for p in parts]


def gather(samples, table):
    seen, out = set(), []

    def add(defs, row, src):
        if LOGIC.search(row) or len(row) > 400:
            return
        for p in split(row):
            # 名前だけ・名前(文字) の左辺は定義。数だけも調べない
            if re.fullmatch(r"[A-Za-z]('|_\(?\w+\)?)?(\([a-z, ]+\))?|\{[^{}]*\}|-?[\d.]+|", p):
                continue
            key = (tuple(defs), p)
            if key not in seen:
                seen.add(key)
                out.append((src, defs, p))
    for line in open(samples):
        name, _, _, _, params, defs, row = line.rstrip("\n").split("\t")
        given = [f"${p.replace(' ', '')}" for p in params.split("␞") if re.fullmatch(r"[^=]+=\s*-?[\d.]+", p)]
        add(given + [d for d in defs.split("␞") if d and d != row and re.match(r"^\s*[A-Za-z]\w*(\([A-Za-z,]+\))?\s*=", d)], row, "サンプル")
    for line in open(table):
        _, how, text = line.rstrip("\n").split("\t")
        if how != "読めない":
            *defs, row = text.split(" ; ")
            add(defs, row, "表")
    return out


POINTS = [[mp.mpf(x) for x in p] for p in (("0.7", "1.3", "0.4", "1.9"), ("2.3", "0.6", "1.7", "0.9"), ("-0.8", "1.6", "2.2", "0.3"), ("3.7", "-1.2", "0.9", "1.1"))]


def own(job):
    """検算の側。(状態, 実部, 虚部)"""
    defs, row = job

    def stop(*_):
        raise expr.Unsure("時間")
    signal.signal(signal.SIGALRM, stop)
    signal.alarm(8)
    try:
        v = expr.value([*defs, row])
        if isinstance(v, mp.matrix):
            return "行列", str(v.tolist()), ""
        if isinstance(v, bool):
            return "読", "真偽", ""
        if not mp.isfinite(v):
            return "未", "無限", ""
        return "値", mp.nstr(mp.re(v), 15), mp.nstr(mp.im(v), 15)
    except expr.Unread as e:
        if not str(e).startswith("文字 "):
            return "読", str(e), ""
        try:
            free, var, got = expr.formula([*defs, row], POINTS)
            got = [({c: str(x) for c, x in at.items()}, mp.nstr(mp.re(v), 15), mp.nstr(mp.im(v), 15)) for at, v in got if not isinstance(v, (bool, mp.matrix)) and mp.isfinite(v)]
            return ("式", got, var) if got else ("読", "式の値が無い", "")
        except expr.Unread as e2:
            return "読", str(e2), ""
        except Exception as e2:
            return "未", f"{type(e2).__name__}: {e2}"[:80], ""
    except expr.Unsure as e:
        return "未", str(e), ""
    except (expr.NoValue, ZeroDivisionError) as e:
        return "無", str(e), ""
    except Exception as e:  # mpmath の中の誤りも「検算できない」
        return "未", f"{type(e).__name__}: {e}"[:80], ""
    finally:
        signal.alarm(0)


def judge(mine, out):
    """エンジンの値（厳密・LaTeX・近似）を検算の値と比べる"""
    if out[0] in ("TIMEOUT", "CRASH"):
        return "止", out[0]
    status, latex, re_, im_, why, v, vi, text, note = out
    if mine[0] == "式":
        return judge_formula(mine, status, latex, f"{status} {why} | {v} {vi} | {text}")
    if mine[0] == "行列" and status in ("found", "guess"):
        return judge_matrix(mine[1], latex)
    got = []
    if status in ("found", "guess") and re_:
        got.append(("厳密", mp.mpf(re_), mp.mpf(im_ or 0)))
        try:
            w = cc.tex(latex)({})
            got.append(("LaTeX", mp.re(w), mp.im(w)))
        except Exception:
            pass
    if v not in ("err", "panic", ""):
        got.append(("近似", mp.mpf(v), mp.mpf(0)))
    got = [g for g in got if not mp.isnan(g[1])]
    if not got and not re.search("値なし|存在しません|存在しない", text + why):
        return "答", f"{status} {why} | {v} {vi} | {text}"
    if mine[0] in ("読", "未", "行列"):
        return mine[0] if mine[0] != "行列" else "読", mine[1]
    if mine[0] == "無":
        return ("無", f"{mine[1]} ↔ {got[0][0]} {latex} {mp.nstr(got[0][1], 8)}") if got else ("合", "")
    w, wi = mp.mpf(mine[1]), mp.mpf(mine[2])
    if not got:
        return "違", f"値なし（{why} {text}） ≠ {mp.nstr(w, 10)}"
    for n, r, i in got:
        tol = 1e-6 * (1 + abs(w)) if n == "近似" else 2e-8 * (1 + abs(w))
        if abs(r - w) > tol or (n != "近似" and abs(i - wi) > tol):
            return "違", f"{n} {latex} {mp.nstr(r, 12)}{'' if not i else ' + i ' + mp.nstr(i, 8)} ≠ {mp.nstr(w, 12)}{'' if not wi else ' + i ' + mp.nstr(wi, 8)}"
    return "合", ""


def judge_formula(mine, status, latex, whole):
    """文字の入った答え。不定積分は答えを微分して中身と比べる"""
    if status not in ("found", "guess"):
        return "答", whole
    _, got, var = mine
    try:
        f = cc.tex(re.sub(r"\+C(?![a-zA-Z_])", "", latex), tuple(got[0][0]))
        seen = 0
        for at, r, i in got:
            e, w = {c: mp.mpmathify(x.replace(" ", "")) for c, x in at.items()}, mp.mpc(r, i)
            try:
                v = mp.diff(lambda t: f({**e, var: t}), e[var]) if var else f(e)
            except (ZeroDivisionError, ValueError):
                return "違", f"{at} で値なし: {latex} ≠ {mp.nstr(w, 8)}"
            if abs(v - w) > 1e-7 * (1 + abs(w)):
                return "違", f"{at}: {latex} = {mp.nstr(v, 8)} ≠ {mp.nstr(w, 8)}"
            seen += 1
        return "合", ""
    except Exception as e:
        return "読", f"答え: {type(e).__name__} {e}"[:120]


def judge_matrix(mine, latex):
    import made
    try:
        v = made.matrix(latex)
        w = mp.matrix(eval(mine, {"mpf": mp.mpf, "mpc": mp.mpc}))
    except Exception as e:
        return "読", f"答え: {e}"[:120]
    return ("合", "") if made.near_matrix(v, w) else ("違", f"{latex} ≠ {mine}"[:300])


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("samples")
    ap.add_argument("table")
    ap.add_argument("--out", default="recheck.tsv")
    ap.add_argument("--part", default="1/1", help="k/n: 行を n つに分けた k 番目だけ")
    ap.add_argument("--list", action="store_true", help="集めた数だけ")
    ap.add_argument("--mine", default="", help="検算の側の値を取っておくファイル（エンジンを直した後の 2 回目から速い）")
    ap.add_argument("--known", action="store_true", help="検算の側が読めた行だけをエンジンに流す")
    ap.add_argument("--half", action="store_true", help="検算の側だけ")
    ap.add_argument("--jobs", type=int, default=4)
    o = ap.parse_args()
    rows = gather(o.samples, o.table)
    k, n = map(int, o.part.split("/"))
    rows = rows[k - 1::n]
    print("集めた行", len(rows), collections.Counter((s, kind(r)) for s, _, r in rows))
    if o.list:
        return
    known = json.load(open(o.mine)) if o.mine and os.path.exists(o.mine) else {}
    name = lambda d, r: ";;".join([*d, r])
    rest = [(d, r) for _, d, r in rows if name(d, r) not in known]
    with multiprocessing.Pool(o.jobs) as pool:
        for (d, r), v in zip(rest, pool.imap(own, rest, chunksize=8)):
            known[name(d, r)] = v
    if o.mine:
        json.dump(known, open(o.mine, "w"), ensure_ascii=False)
    mine = [known[name(d, r)] for _, d, r in rows]
    print("検算の側", collections.Counter(m[0] for m in mine), flush=True)
    if o.half:
        return
    if o.known:
        keep = [k for k, m in enumerate(mine) if m[0] != "読"]
        rows, mine = [rows[k] for k in keep], [mine[k] for k in keep]
    outs = cc.run([";;".join([*d, r]) for _, d, r in rows], limit=10)
    table = collections.defaultdict(collections.Counter)
    with open(o.out, "w") as f:
        for (s, d, r), m, a in zip(rows, mine, outs):
            got, why = judge(m, a)
            table[kind(r)][got] += 1
            print(got, kind(r), s, " ; ".join([*d, r]), why.replace("\n", " ").replace("\t", " "), sep="\t", file=f)
    marks = "合違無止未読答"
    print("種類", *marks, sep="\t")
    for k, t in table.items():
        print(k, *(t[m] for m in marks), sep="\t")


if __name__ == "__main__":
    main()
