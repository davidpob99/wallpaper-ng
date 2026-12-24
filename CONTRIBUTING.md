# Contributing Guidelines

Contributions are welcome! This guide explains how to propose a change to `wallpaper-ng`.

## 1. Branch Structure

This project follows the [Gitflow](https://nvie.com/posts/a-successful-git-branching-model/) branching model:

| Branch | Purpose | Branches off | Merges into |
|--------|---------|--------------|-------------|
| `master` | Production-ready code. Every merge is a tagged release | — | — |
| `develop` | Integration branch for the next release | `master` | — |
| `feature/<issue>-<short-description>` | New features | `develop` | `develop` |
| `bugfix/<issue>-<short-description>` | Bug fixes | `develop` | `develop` |
| `chore/<issue>-<short-description>` | Maintenance: documentation, dependencies, CI | `develop` | `develop` |
| `release/<version>` | Release preparation (version bump, final fixes) | `develop` | `master` and `develop` |
| `hotfix/<issue>-<short-description>` | Urgent fixes for production | `master` | `master` and `develop` |

Never push directly to `master` or `develop`: every change, including hotfixes, goes through a pull request. `release/*` branches are created by the maintainers.

## 2. Branch Naming Convention

Use lowercase, hyphens and the number of the corresponding issue. For example:

* `feature/17-qdbus6-support`
* `bugfix/11-build-fails-locked`
* `chore/25-update-markdowns`

## 3. Issue Management

Before writing code, make sure an issue exists. If there is none, [create one](https://github.com/davidpob99/wallpaper-ng/issues/new) describing the bug, feature or task.

Issues are classified with these labels:

* `bug`: something does not work as expected
* `enhancement`: new functionality or improvement
* `documentation`: documentation changes

## 4. Step-by-Step Workflow

These steps are for changes based on `develop`. For a hotfix, use `master` instead.

1. **Fork the repository** on GitHub and clone your fork (maintainers can clone the repository directly):

   ```bash
   git clone https://github.com/<your-username>/wallpaper-ng.git
   cd wallpaper-ng
   ```

2. **Create your branch** from an up-to-date `develop`:

   ```bash
   git checkout develop
   git pull origin develop
   git checkout -b feature/12-my-new-feature
   ```

3. **Make your changes.** Write code, comments and documentation in British English, and add or update tests when the behaviour changes. If you change the public API or the supported desktops, update `README.md` and the crate documentation in `src/lib.rs` too.

4. **Check your changes.** You need the latest stable version of [Rust](https://www.rust-lang.org/):

   ```bash
   cargo fmt --check
   cargo clippy --all-targets --all-features
   cargo test --all-features
   ```

   `--all-features` includes the optional `from_url` feature. CI also builds the crate with the default features and runs on Linux, Windows and macOS. Most of the code is specific to one platform, so say in the pull request which desktops you have tested.

5. **Commit and push** with clear and descriptive commit messages:

   ```bash
   git push -u origin feature/12-my-new-feature
   ```

6. **Open a pull request** against `develop` (or `master` for hotfixes).

   > Include `Closes #12` in the title or description, with the number of your issue. GitHub only closes issues automatically from the default branch, so issues fixed in `develop` may stay open until the change reaches `master`.

## 5. Pull Request Rules

Before a pull request is merged:

* It must be linked to an issue.
* The CI checks must pass on every platform.
* A maintainer must review contributions from other people.

Once it is merged, delete the branch to keep the repository clean.

## 6. Production Releases

Releases are prepared by the maintainers when `develop` is stable:

1. Create `release/<version>` from `develop`.
2. Update the version in `Cargo.toml`, and in the `from_url` example in `README.md` if it no longer matches.
3. Open a pull request from `release/<version>` to `master` and merge it.
4. Tag the merge commit on `master` as `v<version>` (e.g. `v0.1.2`) and push the tag. The tag must match the version in `Cargo.toml`. The CI workflow runs the tests, publishes the crate to [crates.io](https://crates.io/crates/wallpaper-ng) and creates the GitHub release with generated notes.

   > Published versions can't be overwritten or deleted from crates.io, only yanked, so check everything before you push the tag.

5. Merge the release branch back into `develop`.

Hotfixes follow steps 2 to 5 from their `hotfix/*` branch.
