# One task at a time: handoffs for Codex, Antigravity and Claude Code

The repository is the source of truth. The names below are roles, not account integrations. No external agent is assumed to have repository, SDK, credential or CI access. Give them task instructions and authorized file context only.

## Integration order
1. **Codex, CH-101–103:** validate toolchains and the C++ contract; own src/draft-core, tests and build foundation. Hand off the fixture, DTO fields and test results. Do not build a service.
2. **Antigravity, CH-104 and CH-201–203:** once the draft DTO is frozen, own src/desktop/qml and design docs/approved assets. Match the mockup, keyboard flow, accessibility and RTL requirements. Use an adapter stub only if core integration is not ready; remove it before phase completion.
3. **Claude Code, independent reviewer:** inspect both branches after tests, report bugs with steps, check hard gates, review race conditions/layout/localization and policy. May write tests in an isolated branch after assigning paths. Don't silently rewrite the prototype.
4. **Codex / data agent, CH-302–305:** own pure ranking or tools/patch-pipeline in separate worktrees. Review source access; no private production keys and no undocumented client work.
5. **Orchestrator (owner or selected agent):** owns CMake, .github, shared schemas, merge order, task status, release approvals, and conflict resolution. Integration review follows task completion. Use worktrees on a common base SHA once there is a base commit.

## Copy-paste task prompt
> Work on CH-___ from docs/implementation-plan.md. Read AGENTS.md, README.md, docs/architecture.md and the relevant mockup or fixture. Branch feat/ch-___-kebab-slug from the stated integration SHA in an isolated worktree. Owned paths: ___. Do not edit other paths or publish anything. Implement the task's definition of done and add focused tests. Run what the environment supports; report skipped checks and why. Return the exact commands and results, changed files, base/result commit SHAs, screenshots or performance evidence if relevant, and known blockers. Stop for review if a shared API or scope must change.

## Ready prompts
- **Codex:** “CH-101/102: validate the checked-in Mac Qt path and core-only CTest build, then freeze the DraftState contract. Stay in build targets, src/draft-core and tests. Do not touch QML. Report the minimal supported Qt SDK, compiler and commands.”
- **Antigravity:** “CH-201: implement the full and compact layouts from docs/reference/draft-lab-desktop-concepts.png. Own QML only. No copied iTero UI or production assets from the concept. Preserve stable team identity, keyboard-only focus and legible Persian. Show a screenshot at full width and compact width.”
- **Claude Code:** “Review CH-103/104 using the checked-in synthetic fixture. Probe duplicate/invalid picks, ties, clear/undo behavior, and RTL compact layout. Read-only until an isolated test patch is agreed. Prioritize confirmed defects over stylistic notes.”
- **Data agent:** “CH-304: implement a local-only validated pack format and corruption/rollback fixtures. Do not collect real matches or wire a live key. Provide reproducible and deterministic pack outputs.”
- **Release agent:** “CH-401/404: host-native clean build, CTest and QML smoke. Do not create a public release, send users a build or access signing keys unless the owner explicitly authorizes those actions.”

## Handoff checklist
- Change summary with explicit done/not done and identifiers.
- Build command, test command, pass/fail counts, OS/architecture, Qt/compiler versions.
- UI screenshot if changed; measured hardware and actual metrics if performance claimed.
- Explicit statement about pending Mac, Windows, short-RTL and external service gates.
- No unrelated changes, no credentials and no default-branch modification.
