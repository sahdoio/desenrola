---
name: desenrola-spec
description: Read, create or update Desenrola feature specs, which live as issues in the GitHub Project "Desenrola" (github.com/users/sahdoio/projects/7, repo sahdoio/desenrola), with priority, phase, dependencies and acceptance criteria. Use before implementing a feature, when a spec is missing or outdated, when acceptance criteria change, or when the user asks to plan, split or reprioritize work.
---

# Specs in the GitHub Project

The spec of every feature is an **issue** in `sahdoio/desenrola`, tracked in the Project
[Desenrola](https://github.com/users/sahdoio/projects/7) (number `7`, owner `sahdoio`). Issues, their
titles, comments, labels, milestones and the Project fields are written in **English**, like the
repository. The Notion page (Side Projects →
Desenrola) holds the product vision and dated decisions and links to the Project.

## Read

```bash
gh issue view <n> -R sahdoio/desenrola                    # spec, labels, milestone, blocked-by
gh issue list -R sahdoio/desenrola --state open --limit 50
gh project item-list 7 --owner sahdoio --format json      # Status, Priority, Phase per item
```

Respect `blocked by`: do not start an issue whose blockers are open without telling the user.

## Issue body template

```markdown
## Goal

<what the person can do, and why>

**Priority:** P0 | P1 | P2 | P3

### Depends on

- #<n> <title> | None

### Contract

<endpoints (method, path, body, statuses), screens, data model — when known>

### Acceptance criteria

- [ ] <observable, testable behaviour>

### Out of scope

- <what is deliberately left out>
```

## Create

```bash
gh issue create -R sahdoio/desenrola --title "<title>" --body-file <file> \
  --label backend,frontend --milestone "<milestone>"
gh project item-add 7 --owner sahdoio --url <issue-url>
```

Then set the Project fields `Status`, `Priority` and `Phase` (`gh project field-list 7 --owner
sahdoio` for ids, `gh project item-edit` to set them), and add dependencies as `blocked by`
relationships when the dependency is another issue.

## Update

- Edit the body with `gh issue edit <n> -R sahdoio/desenrola --body-file <file>`, preserving the
  template and checked boxes. Keep the stack references current (Axum/SQLx backend, Next.js on
  Cloudflare Workers, ports and adapters).
- When code reveals a needed behaviour change, update the issue **before** the code, and say so
  to the user.
- Write the body to a temp file in the scratchpad, never into the repository.

## Rules

- Ask before creating, closing or reprioritizing issues unless the user asked for it; editing an
  issue to match an agreed change is fine.
- Do not create `specs/` or spec files in the repository.
- Product decisions with a date go to Notion as well (the "Stack vigente" / "Arquitetura vigente"
  sections). The Notion page is the owner's own notes and stays in Portuguese.
- Text the end user reads (examples of messages, audio phrases) may be quoted in pt-BR inside an
  English spec.
