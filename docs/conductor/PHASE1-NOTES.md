# Phase 1 — implementation anchors (one-window checklist dashboard)

Findings from reading `crates/warp_tui/src/transcript_view.rs` +
`agent_block_sections.rs`. These are the concrete hooks to build against.

## Data source (already aggregates all agents)
- `BlocklistAIHistoryModel` — **singleton**, holds ALL conversations.
  - `BlocklistAIHistoryModel::handle(ctx)` / `::as_ref(ctx)`
  - `.conversation(conversation_id)` → conversation; `.get_task(task_id)`
  - `should_show_task_in_blocklist(task)` gate (from `warp::tui_export`)
- One **conversation ≈ one worker/agent**; its todo list is that worker's checklist.
- Todo rows render as `&[(String, TodoStatus)]` via
  `agent_block_sections::render_todo_list_section(states, id, todos, ...)`.

## Refresh signals (subscribe to these on BlocklistAIHistoryModel)
- `UpdatedTodoList` — a checklist changed
- `UpdatedConversationStatus` — running/stopped (drives InProgress vs Stopped glyph)
- `StartedNewConversation` / `CreatedSubtask` — a new worker appeared
- `RemoveConversation` / `DeletedConversation` — a worker went away
- `OrchestrationConfigUpdated` — orchestration/plan changed

## Plan
New `TuiView` (working name `ChecklistDashboardView`) in `crates/warp_tui`:
1. Subscribe to `BlocklistAIHistoryModel` for the events above → `ctx.notify()`.
2. On render: iterate all conversations, for each pull its todo projection, render a
   labeled section (worker title + status) reusing `render_todo_list_section`.
3. Stack sections in a `TuiScrollable`; finished workers stay pinned (they remain
   conversations in the model until removed).
4. Read-only — no actions that mutate agent state. View controls only: collapse per
   worker, scroll.

## Open wiring question (resolve when implementing)
Where the dashboard mounts in the UI: a side pane in the session view vs a togglable
overlay. Follow how `TuiTranscriptView` is mounted by its parent session view; add the
dashboard as a sibling pane. Confirm against the pane/split code once the baseline runs.
