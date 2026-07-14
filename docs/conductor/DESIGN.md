# Conductor — design

A custom orchestration layer for the Warp fork: one "Conductor" Claude takes the
user's input, splits the work, hands each worker Claude a slice + a checklist,
enforces policy (the "whip"), and surfaces everything in one window.

Guiding rule (from the owner): **custom brain, but built on existing work — do not
reinvent the wheel.** We reuse Claude Code's proven sub-agent engine as the runtime
and add only the custom conductor behavior, the whip, and the Warp UI on top.

## What we reuse vs build

| Layer | Source | Notes |
|-------|--------|-------|
| Agent runtime (spawn workers, message them, run tools) | **Reuse** — Claude Code's sub-agent system | Same mechanism that runs the current session. No new runtime. |
| Per-worker checklist data | **Reuse** — Claude Code `TodoWrite` → Warp `todo.proto` (`TodoItem`, `UpdatePendingTodos`, `MarkTodosCompleted`) | Warp already ingests these via its ClaudeCode harness. |
| Multi-agent plumbing | **Reuse** — `crates/ai/src/agent/orchestration_config.rs`, `warp_multi_agent_client`, `orchestration.proto` (harness includes `ClaudeCode`) | Warp already models N agents under one plan. |
| Conductor brain (decompose + distribute + assign checklists) | **Build (thin)** | A custom conductor agent: a system prompt + policy, not a runtime. |
| The whip (enforce before/after screenshots, gate "done", re-task failures) | **Build (new)** | The genuinely new capability. |
| One-window dashboard (conductor pane + worker panes + aggregated checklists + screenshots) | **Build** — `crates/warp_tui` | Reuses `render_todo_list_section` per worker. |

## Roles

- **Conductor (1):** receives the user's task, decides how to split it, assigns each
  worker a slice + a checklist, watches progress, applies the whip, re-tasks on
  failure, reports up to the user. Does not write feature code itself.
- **Workers (N):** each its own Claude in its own Warp pane. Owns its own checklist
  (source of truth for its items/status). Executes its slice. Produces required
  artifacts (e.g. before/after screenshots for frontend work).
- **User (you):** gives the task + extra context; inspects the dashboard and the
  screenshots; the workers answer to the conductor, the conductor answers to you.

## Data flow

```
you ──task──► Conductor ──split+assign──► Worker 1 ─┐
                  ▲                        Worker 2 ─┤─ each writes its own checklist
                  │                        Worker N ─┘   + artifacts (screenshots)
                  │                             │
                  └───── whip: gate "done" ◄────┘   (reject + re-task if policy unmet)
                  │
              Warp dashboard (one window): every worker's checklist + status + screenshots
```

Checklists are **owned by the workers** and only **mirrored** by the dashboard — the
UI is read-only. The only thing the conductor "controls" is task assignment and the
done/not-done gate; the only thing the user controls is the view.

## The whip (Phase 3)

Policies are declarative rules the conductor enforces before marking a worker done:

- `frontend` slice ⇒ requires a `before` screenshot AND an `after` screenshot
  (captured via the browser tool) attached to the worker's result.
- Missing/!2 screenshots ⇒ worker is **not done**; conductor re-tasks with the gap.
- Screenshots are surfaced in the dashboard next to that worker's checklist so you
  can eyeball before/after without leaving the window.

## Build phases

- **Phase 0** — vanilla fork builds + runs (baseline).
- **Phase 1** — one-window checklist dashboard (read-only, see all workers).
- **Phase 2** — conductor brain: decompose + distribute + assign checklists.
- **Phase 3** — the whip: policy enforcement + before/after screenshots + re-task.

Each phase is usable on its own; we do them in order so there's something working at
every step.
