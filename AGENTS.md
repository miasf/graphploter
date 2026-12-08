# Repository workflow

After completing and verifying requested changes in this repository, commit the files in scope and push the working branch to `origin`. Then merge the working branch directly into the repository's current default branch and push it to `origin`, without opening a pull request (there is no review or CI step, so a PR adds nothing). Fetch and merge the latest default branch first; if the merge conflicts or the push is rejected, do not force-push — report the blocker instead. Report the pushes and the merge result, or the specific blocker if any step fails.

# UI design

For UI design or implementation, read [docs/ui-layout.md](docs/ui-layout.md) and apply its layout and interaction checks to the affected controls.

# Planning documents (文書 1〜8)

When the user says 「文書 N をやって」 (or "do document N"), read `docs/plan-roadmap.md` first. It lists what each document covers, the decisions already made with the user, and how to write it (format, `docs/agent-tiers.md` for the per-step model/effort tier, checking current behaviour in the engine before writing). Write the instructions only, not code, then update the status table in that file.
