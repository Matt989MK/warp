//! Multi-agent checklist dashboard — the "one window" view.
//!
//! Renders one section per live agent conversation, each showing that agent's
//! checklist (its todo list), so every worker's progress is visible together in
//! a single view instead of scrolling each agent block separately.
//!
//! This is a read-only projection over
//! [`BlocklistAIHistoryModel::all_live_conversations`]; it never mutates agent
//! state — the agents own their checklists, this view only mirrors them. Part
//! of the "Conductor" feature (see `docs/conductor/`).

use warp::tui_export::{BlocklistAIHistoryModel, TodoStatus};
use warpui_core::elements::tui::{
    Modifier, TuiContainer, TuiElement, TuiFlex, TuiParentElement, TuiStyle, TuiText,
};
use warpui_core::AppContext;

use crate::tui_builder::TuiUiBuilder;

/// Header glyph shown before each agent's label in the dashboard. Matches the
/// task-list glyph used by agent blocks for visual consistency.
const AGENT_HEADER_GLYPH: &str = "≡";

/// Number of screenshots a worker is expected to attach for frontend work:
/// one "before" and one "after", so the result can be inspected. The whip
/// flags workers below this count.
const REQUIRED_SCREENSHOTS: usize = 2;

/// Renders the aggregated multi-agent checklist dashboard: a title row plus one
/// labeled checklist section per live agent conversation. Reads everything from
/// [`BlocklistAIHistoryModel`]; the result is a passive mirror of what each
/// agent is already reporting.
#[allow(dead_code)]
pub(crate) fn render_checklist_dashboard(app: &AppContext) -> Box<dyn TuiElement> {
    let history = BlocklistAIHistoryModel::as_ref(app);
    let builder = TuiUiBuilder::from_app(app);

    let conversations = history.all_live_conversations();
    if conversations.is_empty() {
        return TuiText::new("No active agents")
            .with_style(builder.muted_text_style())
            .finish();
    }

    let mut column = TuiFlex::column();

    // Dashboard title: how many agents are live right now.
    column.add_child(
        TuiText::new(format!("Agents {}", conversations.len()))
            .with_style(builder.primary_text_style())
            .finish(),
    );

    for (_entity_id, conversation) in conversations {
        let conversation_id = conversation.id();
        // Prefer an explicit conversation title, fall back to the agent name,
        // then a generic label so every section is identifiable.
        let label = conversation
            .title()
            .or_else(|| conversation.agent_name().map(|name| name.to_string()))
            .unwrap_or_else(|| "Agent".to_string());

        // Distinguish the conductor (parent) from its worker child agents so
        // the one window reads as a hierarchy.
        let is_worker = conversation.is_child_agent_conversation();
        let role = if is_worker { "worker" } else { "conductor" };

        let mut section = TuiFlex::column();
        section.add_child(
            TuiText::new(format!("{AGENT_HEADER_GLYPH} {label} · {role}"))
                .with_style(builder.primary_text_style())
                .finish(),
        );

        // Checklist rows: completed items first, then the pending ones, with
        // each item's status resolved the same way agent blocks resolve it.
        let mut rows = TuiFlex::column();
        let mut item_count = 0usize;
        if let Some(list) = history.active_todo_list(&conversation_id) {
            for todo in list.completed_items().iter().chain(list.pending_items()) {
                let status = history
                    .todo_status(&conversation_id, &todo.id)
                    .unwrap_or(TodoStatus::Cancelled);
                let (glyph, glyph_style) = dashboard_todo_glyph(&status, &builder);
                let title_style = match status {
                    TodoStatus::Cancelled => builder
                        .muted_text_style()
                        .add_modifier(Modifier::CROSSED_OUT),
                    TodoStatus::Stopped => builder.muted_text_style(),
                    _ => builder.primary_text_style(),
                };
                rows.add_child(
                    TuiFlex::row()
                        .child(
                            TuiText::new(format!("{glyph} "))
                                .with_style(glyph_style)
                                .finish(),
                        )
                        .child(
                            TuiText::new(todo.title.clone())
                                .with_style(title_style)
                                .finish(),
                        )
                        .finish(),
                );
                item_count += 1;
            }
        }

        if item_count == 0 {
            rows.add_child(
                TuiText::new("(no checklist yet)")
                    .with_style(builder.muted_text_style())
                    .finish(),
            );
        }

        // Indent the rows under the agent header, and separate agents with a
        // blank row below each section.
        section.add_child(TuiContainer::new(rows.finish()).with_padding_left(2).finish());

        // The "whip": for worker agents, surface before/after screenshot
        // status so frontend work can be inspected. A worker is expected to
        // attach two artifacts (before + after); until it has, the row flags
        // that they are still required. Green when satisfied, neutral gray
        // (never yellow) while pending.
        if is_worker {
            let attached = conversation.artifacts().len();
            let (text, style) = if attached >= REQUIRED_SCREENSHOTS {
                (
                    format!("before/after screenshots {attached}/{REQUIRED_SCREENSHOTS} attached"),
                    builder.success_glyph_style(),
                )
            } else {
                (
                    format!(
                        "before/after screenshots {attached}/{REQUIRED_SCREENSHOTS} — required before done"
                    ),
                    builder.muted_text_style(),
                )
            };
            section.add_child(
                TuiContainer::new(TuiText::new(text).with_style(style).finish())
                    .with_padding_left(2)
                    .finish(),
            );
        }

        column.add_child(
            TuiContainer::new(section.finish())
                .with_padding_bottom(1)
                .finish(),
        );
    }

    column.finish()
}

/// Status glyph and style for one checklist row. Mirrors `todo_glyph` in
/// `agent_block_sections` so the dashboard reads identically to agent blocks.
fn dashboard_todo_glyph(status: &TodoStatus, builder: &TuiUiBuilder) -> (&'static str, TuiStyle) {
    match status {
        TodoStatus::Pending => ("◌", builder.primary_text_style()),
        TodoStatus::InProgress => ("•", builder.attention_glyph_style()),
        TodoStatus::Completed => ("✓", builder.success_glyph_style()),
        TodoStatus::Cancelled | TodoStatus::Stopped => ("■", builder.muted_text_style()),
    }
}
