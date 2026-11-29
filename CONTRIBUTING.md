# Contributing Guide

When contributing to this repository, please first discuss the change you wish to make via an issue, email,
or any other method with the owners of this repository before making any changes. This way we can guide
you through the process and give feedback.

## Pull Request Process

You can contribute changes to this repo by opening a pull request:

1. After forking this repository to your Git account, make the proposed changes on your forked branch.
2. Run the checks locally (see [Quick Start](#quick-start)).
3. Commit your changes and push them to your forked repository.
4. Navigate to the main project repository and select the _Pull Requests_ tab.
5. Click the _New pull request_ button, then select the option "Compare across forks".
6. Leave the base branch set to `main`. Set the compare branch to your forked branch, and open the pull request.
7. Once your pull request is created, ensure that all checks have passed and that your branch has no conflicts with the base branch. If there are any issues, resolve these changes in your local repository, and then commit and push them to Git.
8. Similarly, respond to any reviewer comments or requests for changes by making edits to your local repository and pushing them to Git.
9. Once the pull request has been reviewed, those with write access to the branch will be able to merge your changes into the project repository.

If you need more information on the steps to create a pull request, you can find a detailed walkthrough in the [GitHub documentation][pull-requests-docs].

## Quick Start

You need Rust 1.100 or newer, Zig 0.17.1, and [just](https://just.systems). The first build compiles fmc's terminal library, which takes a few minutes once; [docs/development.md](docs/development.md) explains each step.

```sh
just native     # build the terminal library once
just run        # run fmc on the current folder
just verify     # format, lint, test, and licence checks, as CI runs them
```

Before you open a pull request:

- Run `just verify` and make sure it passes.
- Add or update tests for the behaviour you change.
- Update the documentation in `docs/` when a user would notice the change, and add an entry under `[Unreleased]` in `CHANGELOG.md`.
- Write commit messages as `type(scope): what changed`, for example `fix(diff): fit short diffs to the pane`.

<!-- References -->

[pull-requests-docs]: https://docs.github.com/en/pull-requests/collaborating-with-pull-requests/proposing-changes-to-your-work-with-pull-requests/creating-a-pull-request-from-a-fork
