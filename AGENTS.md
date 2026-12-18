# Chercio agent instructions

Start with README.md, docs/implementation-plan.md, docs/architecture.md, and the relevant task in docs/agent-handoffs.md. Work on one CH task at a time. The product is an offline-first Persian/English manual League draft practice app; keep it lightweight and explainable. The approved mockup is docs/reference/draft-lab-desktop-concepts.png.

- Use a separate branch/worktree from the current integration SHA. Keep changes inside the task's assigned paths. Ask the orchestrator before changing another owner's code, public interface, CI, dependencies or large assets.
- Preserve stable Blue/Red identity on RTL layouts. Use Arad for Persian; never rely on fallback rendering silently. Use Qt translation IDs for new visible QML strings and keep them separate from ranking reason IDs.
- Use kebab-case directories and C++/docs/test filenames; PascalCase QML component filenames are mandatory where files define types. Preserve conventions such as CMakeLists.txt, CMakePresets.json, README.md and AGENTS.md. C++ identifiers can't contain hyphens; use PascalCase type names and snake_case functions/variables.
- No client hooks, automatic picks/actions, hidden player data, overlays, live API credentials, network-setting changes, external agent uploads, git pushes, submissions, publishing or signing under a task unless separately authorized and scoped. Never read, log or request secrets in prompts or test fixtures.
- No reported win uplift from observational stats. Label mock data synthetic; don't use iTero content/data or generated portraits as production assets. Keep the offline workflow actionable without server or client login.
- Run engine tests plus relevant build/QML smoke. Use test evidence, not promises. Report base and result SHAs (if committed), paths, commands and exact outcomes, screenshot if relevant, limitations and remaining blockers. Never call a phase done on unrun OS, locale, or hardware gates.
