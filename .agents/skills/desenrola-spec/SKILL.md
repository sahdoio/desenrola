---
name: desenrola-spec
description: Read, create or update Desenrola feature specs, which live as issues in the GitHub Project "Desenrola" (github.com/users/sahdoio/projects/7, repo sahdoio/desenrola), with priority, phase, dependencies and acceptance criteria. Use before implementing a feature, when a spec is missing or outdated, when acceptance criteria change, or when the user asks to plan, split or reprioritize work.
---

# Specs in the GitHub Project

The spec of every feature is an **issue** in `sahdoio/desenrola`, tracked in the Project
[Desenrola](https://github.com/users/sahdoio/projects/7) (number `7`, owner `sahdoio`). Issues are
written in **Brazilian Portuguese** (unlike repository files). The Notion page (Side Projects →
Desenrola) holds the product vision and dated decisions and links to the Project.

## Read

```bash
gh issue view <n> -R sahdoio/desenrola                    # spec, labels, milestone, blocked-by
gh issue list -R sahdoio/desenrola --state open --limit 50
gh project item-list 7 --owner sahdoio --format json      # Status, Prioridade, Fase per item
```

Respect `blocked by`: do not start an issue whose blockers are open without telling the user.

## Issue body template (pt-BR)

```markdown
## Objetivo

<what the person can do, and why>

**Prioridade:** P0 | P1 | P2 | P3

### Depende de

- #<n> <title> | Nenhuma

### Contrato

<endpoints (method, path, body, statuses), screens, data model — when known>

### Critérios de aceite

- [ ] <observable, testable behaviour>

### Fora do escopo

- <what is deliberately left out>
```

## Create

```bash
gh issue create -R sahdoio/desenrola --title "<título>" --body-file <file> \
  --label backend,frontend --milestone "<milestone>"
gh project item-add 7 --owner sahdoio --url <issue-url>
```

Then set the Project fields `Status`, `Prioridade` and `Fase` (`gh project field-list 7 --owner
sahdoio` for ids, `gh project item-edit` to set them), and add dependencies as `blocked by`
relationships when the dependency is another issue.

## Update

- Edit the body with `gh issue edit <n> -R sahdoio/desenrola --body-file <file>`, preserving the
  template and checked boxes. Keep the stack references current (Axum/SQLx backend, Next.js on
  Cloudflare Workers, ports and adapters) — never Laravel or Inertia.
- When code reveals a needed behaviour change, update the issue **before** the code, and say so
  to the user.
- Write the body to a temp file in the scratchpad, never into the repository.

## Rules

- Ask before creating, closing or reprioritizing issues unless the user asked for it; editing an
  issue to match an agreed change is fine.
- Do not create `specs/` or spec files in the repository.
- Product decisions with a date go to Notion as well (the "Stack vigente" / "Arquitetura vigente"
  sections), in Portuguese.
