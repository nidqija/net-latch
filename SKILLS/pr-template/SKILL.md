---
name: pr-template
description: >-
  Formats Pull Request titles and feature descriptions for netlatch_project so they
  cleanly feed into the automated CHANGELOG.md GitHub Action on merge to main. Use
  this skill whenever the user asks to draft a PR message, open a Pull Request,
  summarize branch changes for a PR, or format a feature description.
---

# Pull Request Message & Template Skill

This project uses [.github/workflows/changelog.yml](../../.github/workflows/changelog.yml) to automatically generate `CHANGELOG.md` entries whenever a PR is merged into `main`. Because the PR **title** and **body** are written directly into `CHANGELOG.md`, every PR message must follow this structure.

## Steps to Draft or Create a PR

1. **Inspect the branch diff**:
   Compare the current branch against `main` (`git status` and `git diff main...HEAD`) to identify all changed Rust modules (e.g., `client`, `server`), dependencies in `Cargo.toml`, and behavior changes.
2. **Load the canonical template**:
   Read [pull_request_template.md](./resources/pull_request_template.md).
3. **Format the PR Title**:
   Use a concise imperative title that reads cleanly as a changelog heading:
   - Format: `<type>(<scope>): <short summary>` (e.g., `feat(client): add TCP handshake retry logic`)
   - Common types: `feat`, `fix`, `refactor`, `perf`, `docs`, `chore`, `test`
4. **Fill the PR Body (Feature Description)**:
   - Follow the sections in [pull_request_template.md](./resources/pull_request_template.md) (`**Summary**`, `**Changes Made**`, and optional `**Technical / Breaking Notes**`).
   - Keep descriptions focused on **developer-relevant changes** (modules touched, protocol/API behavior, new crates), since the body is published verbatim under `### Feature Description` in `CHANGELOG.md`.
   - Remove unused optional sections or placeholder `<!-- ... -->` comments (note: `changelog.yml` also strips HTML comments automatically).
5. **Validate before submitting**:
   - Confirm the title has no trailing period and clearly states the change.
   - If creating the PR via `gh pr create`, pass `--title` and `--body-file` (rather than inline shell strings) so markdown formatting and code spans are preserved cleanly.
