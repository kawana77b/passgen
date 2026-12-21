---
name: set-version
description: Set a new passgen version - lint and format, update the version files, commit, push, and create the local release tag. Use only when the user asks to bump, update or set the version, or to prepare a release.
argument-hint: "[x.y.z]"
---

# Set version

Requested version: $ARGUMENTS

The user pushes the tag. Pushing it starts `.github/workflows/release.yml`, so never do it yourself.

If a step fails or a precondition is not met, stop and report it. Do not force, stash or discard anything to get past it.

## 1. Decide the version

- The user chooses the version. If they gave none, ask. Do not pick one yourself.
- Write it as `x.y.z`, without a leading `v`. The release workflow only runs for tags of the form `v*.*.*`.
- It only has to be greater than the current `version` in `Cargo.toml`, comparing the numbers from left to right. Skipping numbers is fine. Do not argue about whether it fits SemVer.

## 2. Check the starting point

```sh
git fetch origin --tags
git status -sb
git tag --list "vX.Y.Z"
```

- The branch must be `main` and not behind `origin/main`.
- The tag must not exist yet.
- The working tree must be clean. If it is not, ask the user what to do with the changes.
- If `main` has unpushed commits, list them to the user, as step 5 pushes them too.

## 3. Lint and format

```sh
cargo fmt
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
```

Fix what clippy reports, then run the commands again until they pass. If this changed any files, commit them now, separately from the version, for example as `style: apply cargo fmt`. If a test fails, or a fix would change behavior, stop and ask.

## 4. Update the files and commit

1. `Cargo.toml`: `version` under `[package]`.
2. `Cargo.lock`: run `cargo check`, which updates the `passgen` entry. Do not run `cargo update`, which would also change dependencies.
3. `README.md`: the example tag in the Release section.

Look for other mentions of the old version with `git grep -nF "<old version>"`. Update only those that mean the passgen version, not dependencies that happen to share the number.

Check with `git diff` that only version numbers changed, then:

```sh
cargo check --locked
git add Cargo.toml Cargo.lock README.md
git commit
```

The subject is always `chore: set version to X.Y.Z`. List the changed files briefly in the body.

## 5. Push the commit

```sh
git push --no-follow-tags origin main
```

## 6. Create the tag

Only after the push has succeeded, tag the version commit. The message is the tag name:

```sh
git tag -a "vX.Y.Z" -m "vX.Y.Z"
git show --no-patch "vX.Y.Z"
```

If signing fails, report it. Do not create an unsigned tag instead.

## 7. Report

Tell the user the version, the commits made and that the tag exists only locally. Give them the command that starts the release:

```sh
git push origin vX.Y.Z
```
