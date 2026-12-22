//! Deterministic token budgets for bounded answers.
//!
//! An agent knows its remaining context window in tokens, not in items or
//! bytes. `token_budget` lets it ask for "whatever fits" and receive an
//! honest account of what was dropped to fit.

use blazingly_json::{Value, json};
use std::cell::Cell;

/// Four bytes of serialized JSON per token: a deterministic offline estimate,
/// deliberately conservative for ASCII-dominated source text.
const BYTES_PER_TOKEN: usize = 4;

/// Operations that trim their answer to `token_budget` and report what they
/// dropped. The catalog offers the argument to exactly these, so the list
/// follows the compiled capabilities rather than naming an absent operation.
pub(crate) fn honoured() -> &'static [&'static str] {
    match (cfg!(feature = "search"), cfg!(feature = "git")) {
        (true, true) => &[
            "context_bundle",
            "architecture_inventory",
            "change_impact",
            "ci_restrictions",
            "git_history",
            "git_read_blob",
            "graph_diff",
            "query_graph",
            "read_source",
            "search_code",
            "trace_endpoint",
        ],
        (true, false) => &[
            "context_bundle",
            "architecture_inventory",
            "ci_restrictions",
            "query_graph",
            "read_source",
            "search_code",
            "trace_endpoint",
        ],
        (false, true) => &[
            "context_bundle",
            "architecture_inventory",
            "change_impact",
            "ci_restrictions",
            "git_history",
            "git_read_blob",
            "graph_diff",
            "query_graph",
            "read_source",
            "trace_endpoint",
        ],
        (false, false) => &[
            "architecture_inventory",
            "ci_restrictions",
            "context_bundle",
            "query_graph",
            "read_source",
            "trace_endpoint",
        ],
    }
}

/// Records that an operation could not apply the requested budget.
///
/// A caller sets `token_budget` to protect its context window, so a budget
/// that was not applied has to be visible in the answer. It is reported, never
/// refused: these operations are read-only and lossless, a caller reads the
/// same `token_budget` block from every operation, and an argument a tool
/// cannot use is not a reason to withhold the evidence it was asked for.
///
/// # Errors
///
/// Returns a caller error for a malformed or zero budget.
pub(crate) fn annotate_unapplied(
    tool: &str,
    args: &Value,
    report: &mut Value,
) -> Result<(), String> {
    let Some(budget) = requested(args)? else {
        return Ok(());
    };
    if honoured().contains(&tool) {
        return Ok(());
    }
    // `fit` already wrote the trim. Replacing it would report applied:false
    // and dropped_items:0 for a budget that was applied.
    if report
        .pointer("/token_budget/applied")
        .and_then(Value::as_bool)
        == Some(true)
    {
        return Ok(());
    }
    let estimated = estimate(report);
    if let Some(object) = report.as_object_mut() {
        object.insert(
            "token_budget".to_owned(),
            json!({
                "requested": budget,
                "estimated_tokens": estimated,
                "estimator": "serialized bytes / 4",
                "dropped_items": 0,
                "fit": estimated <= budget,
                "applied": false,
                "applied_by": honoured()
            }),
        );
    }
    Ok(())
}

pub(crate) fn requested(args: &Value) -> Result<Option<usize>, String> {
    let Some(budget) = super::optional_u64(args, "token_budget")? else {
        return Ok(None);
    };
    if budget == 0 {
        return Err("token_budget must be a positive integer".to_owned());
    }
    Ok(Some(usize::try_from(budget).unwrap_or(usize::MAX)))
}

pub(crate) fn estimate(value: &Value) -> usize {
    blazingly_json::to_vec(value).map_or(0, |bytes| bytes.len().div_ceil(BYTES_PER_TOKEN))
}

// Clippy 1.97 flags the `const` initializer below as non-const, and an allow
// on the macro call itself is ignored, so the slot lives in its own module.
#[allow(clippy::missing_const_for_thread_local)]
mod envelope_slot {
    use std::cell::Cell;

    thread_local! {
        /// Serialized bytes of what `operations::call` attaches after the
        /// operation answered (the `repository_context` block), for the call
        /// running on this thread.
        pub(super) static ENVELOPE_BYTES: Cell<usize> = const { Cell::new(0) };
    }
}
use envelope_slot::ENVELOPE_BYTES;

/// States the size of the `repository_context` block attached after the
/// operation for one budgeted call and restores the previous size when
/// dropped. Without a `token_budget` the context is not built.
pub(crate) struct Envelope(usize);

impl Envelope {
    pub(crate) fn hold(args: &Value, context: impl FnOnce() -> Option<Value>) -> Option<Self> {
        args.get("token_budget")?;
        let block = json!({"repository_context": context()?});
        let bytes = blazingly_json::to_vec(&block).map_or(0, |bytes| bytes.len());
        Some(Self(ENVELOPE_BYTES.with(|cell| cell.replace(bytes))))
    }
}

impl Drop for Envelope {
    fn drop(&mut self) {
        ENVELOPE_BYTES.with(|cell| cell.set(self.0));
    }
}

/// Bytes an operation's own bookkeeping may still add after the trim, such
/// as a `truncated` flag turning true or a growing graph age.
const BOOKKEEPING_SLACK: usize = 32;

/// Tokens kept free for what is added after the trim: the receipt itself at
/// its widest, the attached `repository_context` block, and the slack.
fn reserve(budget: usize) -> usize {
    let widest = json!({"token_budget": {
        "requested": budget,
        "estimated_tokens": u32::MAX,
        "estimator": "serialized bytes / 4",
        "dropped_items": u32::MAX,
        "fit": false,
        "applied": true
    }});
    let receipt = blazingly_json::to_vec(&widest).map_or(0, |bytes| bytes.len());
    let envelope = ENVELOPE_BYTES.with(Cell::get);
    (receipt + envelope + BOOKKEEPING_SLACK).div_ceil(BYTES_PER_TOKEN)
}

/// Trims the arrays named by `pointers`, in order, from the tail until the
/// whole report fits the budget, then records the outcome under
/// `token_budget`. Without a requested budget the report is returned intact
/// and unannotated. The receipt is re-measured on the final answer by
/// [`finalize`], so `estimated_tokens` and `fit` describe what is sent.
pub(crate) fn fit(report: &mut Value, budget: Option<usize>, pointers: &[&str]) {
    fit_with_companion(report, budget, pointers, None);
}

/// Trims a companion array in lockstep with the array it describes.
pub(crate) fn fit_with_companion(
    report: &mut Value,
    budget: Option<usize>,
    pointers: &[&str],
    companion: Option<(&str, &str)>,
) {
    let Some(budget) = budget else {
        return;
    };
    let target = room(budget);
    let mut dropped = 0usize;
    for pointer in pointers {
        let paired = companion.and_then(|(main, paired)| (*pointer == main).then_some(paired));
        dropped += fit_array(report, target, pointer, paired);
    }
    receipt(report, budget, dropped);
}

pub(crate) fn room(budget: usize) -> usize {
    budget.saturating_sub(reserve(budget)).max(1)
}

pub(crate) fn receipt(report: &mut Value, budget: usize, dropped: usize) {
    let estimated = estimate(report);
    if let Some(object) = report.as_object_mut() {
        object.insert(
            "token_budget".to_owned(),
            json!({
                "requested": budget,
                "estimated_tokens": estimated,
                "estimator": "serialized bytes / 4",
                "dropped_items": dropped,
                "fit": estimated <= budget,
                "applied": true
            }),
        );
    }
}

/// Re-measures a `token_budget` receipt on the finished answer, after the
/// envelope fields were attached, so the estimate and `fit` are what the
/// caller receives rather than what the operation produced before them.
pub(crate) fn finalize(report: &mut Value) {
    let Some(budget) = report
        .pointer("/token_budget/requested")
        .and_then(Value::as_u64)
    else {
        return;
    };
    // The receipt's own digits and its fit flag change its size; a few passes
    // reach the fixed point where the receipt describes itself too.
    for _ in 0..4 {
        let estimated = estimate(report) as u64;
        if report.pointer("/token_budget/estimated_tokens") == Some(&json!(estimated))
            && report.pointer("/token_budget/fit") == Some(&json!(estimated <= budget))
        {
            return;
        }
        if let Some(receipt) = report
            .pointer_mut("/token_budget")
            .and_then(Value::as_object_mut)
        {
            receipt.insert("estimated_tokens".to_owned(), json!(estimated));
            receipt.insert("fit".to_owned(), json!(estimated <= budget));
        }
    }
}

/// Halving keeps the number of full re-estimates logarithmic in the array
/// length; the final single-item steps make the cut close to minimal.
pub(crate) fn fit_array(
    report: &mut Value,
    budget: usize,
    pointer: &str,
    companion: Option<&str>,
) -> usize {
    let mut dropped = 0usize;
    while estimate(report) > budget {
        let Some(items) = report.pointer_mut(pointer).and_then(Value::as_array_mut) else {
            break;
        };
        if items.is_empty() {
            break;
        }
        let step = if items.len() > 32 { items.len() / 2 } else { 1 };
        let remaining = items.len() - step;
        items.truncate(remaining);
        if let Some(paired) = companion
            .and_then(|pointer| report.pointer_mut(pointer))
            .and_then(Value::as_array_mut)
        {
            paired.truncate(remaining);
        }
        dropped += step;
    }
    dropped
}

#[cfg(test)]
#[path = "token_budget_tests.rs"]
mod tests;
