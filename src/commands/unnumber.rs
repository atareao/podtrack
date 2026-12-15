//! `unnumber` — anula el `number` de todos los episodios no publicados.

use crate::commands::{Ctx, DRY_RUN_LINE, Rendered, bytes_to_string, save_quiet};
use crate::error::PodtrackError;
use crate::model::Status;
use crate::tracker::save_tracker;
use serde_json::Value;

/// Parámetros de `unnumber`.
#[derive(Debug, Clone)]
pub struct UnnumberParams {
    /// Previsualizar sin escribir.
    pub dry_run: bool,
}

/// Ejecuta `unnumber`.
pub fn run(
    ctx: &Ctx<'_>,
    params: &UnnumberParams,
    json_mode: bool,
) -> Result<Rendered, PodtrackError> {
    let tracker = ctx.tracker;

    // Encontrar episodios no publicados con número.
    let mut changes = Vec::new();
    for (idx, ep) in tracker.episodes.iter().enumerate() {
        if ep.status != Status::Published
            && let Some(n) = ep.number
        {
            changes.push((idx, n, ep.slug_str().unwrap_or("").to_string()));
        }
    }

    // Si no hay cambios, salida idempotente (no escribir ni .bak).
    if changes.is_empty() {
        if json_mode {
            return Ok(Rendered::stdout(crate::json::unnumber_document(
                &ctx.show.slug,
                Vec::new(),
                params.dry_run,
            )));
        }
        let mut out = String::new();
        out.push_str("No había nada que anular. Total: 0\n");
        return Ok(Rendered::stdout(out));
    }

    let mut work = tracker.clone();
    for (idx, _old_number, _) in &changes {
        work.episodes[*idx].number = None;
    }

    if json_mode {
        if !params.dry_run {
            save_quiet(&ctx.show.tracker, &ctx.show.name, &work)?;
        }
        let changes_json: Vec<Value> = changes
            .iter()
            .map(|(idx, old_number, _slug)| {
                let mut fields = crate::json::episode_fields(&work.episodes[*idx]);
                fields.insert("old_number".to_string(), serde_json::json!(*old_number));
                Value::Object(fields)
            })
            .collect();
        return Ok(Rendered::stdout(crate::json::unnumber_document(
            &ctx.show.slug,
            changes_json,
            params.dry_run,
        )));
    }

    let mut out = Vec::new();
    let mut err = Vec::new();
    if params.dry_run {
        out.extend_from_slice(format!("{DRY_RUN_LINE}\n").as_bytes());
    }

    for (_, old_number, slug) in &changes {
        out.extend_from_slice(format!("  Anulando #{old_number} ({slug})\n").as_bytes());
    }
    out.extend_from_slice(format!("  Total: {}\n", changes.len()).as_bytes());

    if !params.dry_run {
        save_tracker(&ctx.show.tracker, &ctx.show.name, &work, &mut out, &mut err)?;
    }

    Ok(Rendered::new(bytes_to_string(out), bytes_to_string(err)))
}
