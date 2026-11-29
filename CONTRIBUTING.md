# Contributing to Rovarch

## Working on the code

Rovarch is a Rust application built on GTK4 and libadwaita. Read
[AGENTS.md](AGENTS.md) for the layout rules before touching the tree.

A healthy change:

- compiles, and passes `cargo fmt --check`,
  `cargo clippy --all-targets -- -D warnings`, and `cargo test`
- keeps the code self-explanatory, with no comments that restate the code
- is green on the `check` workflow in CI

## Commit messages

Write a short imperative line in the present tense, with no prefix:

```
Fix region list for Chile
Remove telemetry bar from the Play page
Bump to v0.4.0
```

Add a body when the reasoning matters. The release workflow builds release
notes from the commit log, so a clear first line ends up on the public
release page.

## Releasing

Releases are automated: a push to `main` whose first line starts with
`release:` triggers the `release` workflow, which reads `version` from
`Cargo.toml`, builds the AppImage, and creates the tag and GitHub release.

1. **Bump** — set `version` in `Cargo.toml`. Prerelease versions use
   `X.Y.Z-<id>` (for example `0.6.0-beta.1`); the workflow marks those as
   prereleases automatically.
2. **Commit** — the pushed commit's first line starts with `release:`, for
   example `release: v0.6.0`, with a body summarizing what changed.
3. **Verify** — watch the `release` workflow run; the published result is
   tag `vX.Y.Z` plus a release named `vX.Y.Z` with notes cut from the
   commit log since the previous tag.

### Release anti-patterns (do not do these)

- **Never create tags or releases by hand** for a version the workflow owns
  — it refuses with `Tag vX.Y.Z already exists`, and a hand-made release
  bypasses the AppImage build and checksums.
- **Never rename or delete a published tag.** A wrong release *name* or
  notes get fixed in place on the release page; the tag stays.
- **Never bump `Cargo.toml` without the `release:` prefix** — the commit
  then produces no release and the version is ahead of any tag.

## Artificial intelligence

AI assistance is allowed and common here. See
[AI_USAGE_POLICY.md](AI_USAGE_POLICY.md) for the rules on authorship and
review.
