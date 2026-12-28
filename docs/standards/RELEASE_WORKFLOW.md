# Release Workflow — Dev/Public Dual-Repo Standard

**Canonical reference for shipping releases across the ITHMB projects.**
Applies to `Ithmb-Codec` and `Ithmb-Codec-Web`. Both repos' `AGENTS.md`,
`docs/RELEASING.md`, and `docs/FEATURES.md` (web) point here — if the workflow
changes, change THIS file, not the copies.

## The two remotes

| Remote | Repo | Visibility | Purpose | CI |
| ------ | ---- | ---------- | ------- | -- |
| `origin` | `*-Dev` (e.g. `Ithmb-Codec-Dev`, `Ithmb-Codec-Web-Dev`) | **PRIVATE** | Editing repo — ALL work happens here | CI runs; the development gate |
| `public` | the public repo (e.g. `Ithmb-Codec`, `Ithmb-Codec-Web`) | **PUBLIC** | Shipped repo — the published code / source-audit mirror | CI runs where configured; green before every tag |

**Dev CI is the development gate; public CI is the release gate.** Both run the
same workflows. Red dev CI gets fixed forward on dev. (An older revision of
this file said dev CI was billing-blocked — that was stale.)

## Two public shapes

The mirrors differ; do not apply one repo's history rule to the other.

- **Web (`ithmb-codec-web`)** — public `main` is **one orphan commit** per
  publish, rebuilt from the allowlisted dev tree (see the web repo's
  `docs/SOURCE-PUBLISH.md`), with the release tag pointing at it. It is a
  source-audit mirror and is not a deploy source. No CI on the mirror.
- **Codec and plugin** — public `main` keeps a **squashed public history**:
  thematically grouped commits (one per logical unit) cherry-picked from dev
  and tree-verified. Signed `vX.Y.Z` tags live on public and gate the release
  workflow.

## The ritual (every release)

1. **All work on dev `main` first.** Commit on `origin/main`, push `origin main`.
2. **Version + changelog on dev.** Bump the version (web: `package.json`;
   Rust: workspace `Cargo.toml` — then `cargo build` once so `Cargo.lock` syncs)
   and add a Keep-a-Changelog entry in the same batch.
3. **Verify locally** before shipping: web `bun run check:local` (and the
   Playwright suite, `BASE_URL` local); Rust `./scripts/local-ci.sh`.
4. **Build the public branch thematically.**
   - **Web:** rebuild the orphan commit from the allowlisted dev tree
     (`docs/SOURCE-PUBLISH.md` in `ithmb-codec-web-dev`). One commit, one tag.
   - **Codec / plugin:** `git checkout -B public-ship public/main`,
     `git cherry-pick -n <dev-commits>` (collapse split/revert pairs into one
     clean commit; exclude stray binaries like core dumps — see rule below).
5. **Tree-verify before pushing:** `git diff --quiet <dev-head> <public-branch>`
   must exit 0 (identical trees). Never push public without this check.
6. **Push public:** web — force-push the new orphan commit to `public/main`;
   codec/plugin — `git push public public-ship:main` (then delete the branch).
7. **Tag on public:** `git tag -s vX.Y.Z` + `git push public vX.Y.Z` for codec
   and plugin. The web mirror tag points at the orphan commit (traceability
   only; the web is not published to a registry).
8. **Codec publish:** once public CI is green on the tag, `cargo publish`
   (manual, explicit confirmation) and the tag-gated workflow builds the GitHub
   Release and PyPI wheels.
9. **Web deploy:** direct upload to Cloudflare Pages (`bun run build:pages` →
   `wrangler pages deploy`), not a build from the mirror. Verify the live site
   after shipping.

## Rules

- **Never push dev `main` to `public` directly** — always the squash/orphan
  ritual above, tree-verified.
- **Never append to the web mirror** — it is rebuilt as one orphan commit on
  every publish.
- **Keep the trees in sync:** dev `main` and `public/main` must always have
  identical trees. If they diverge (e.g. a correction after shipping), the fix
  is a deliberate, user-approved history rewrite (`--force-with-lease`), not a
  new drift.
- **Never let a stray binary reach public history.** A core dump or build
  artifact swept into a dev commit must be excluded from the public branch
  (and gitignored) before shipping.
- **No dependabot on public.** Dependency bumps flow dev-first like any change
  (local checks: Rust `cargo-outdated` in `local-ci.sh`, web `npm run check:deps`).
- **Corrections to a just-shipped release** fold back into that version (amend +
  force-update + re-tag) rather than spawning a patch release for a revert.
