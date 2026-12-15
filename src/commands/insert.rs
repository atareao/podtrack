//! `insert` — inserta un episodio en el hueco de otro (por slug), desplazando
//! solo fechas de los posteriores. Nunca toca `number` (publicados congelados,
//! no publicados sin número) ni renombra material: la migración de layout es
//! trabajo de `migrate-material`/`rename-material`.

use serde_json::{Value, json};

use crate::commands::{Ctx, DRY_RUN_LINE, Rendered, save_quiet};
use crate::error::PodtrackError;
use crate::json;
use crate::model::{Date, Episode, Slug, Status, next_slot, parse_iso, slugify, unique_slug};
use crate::tracker::save_tracker;

/// Parámetros de `insert`.
#[derive(Debug, Clone)]
pub struct InsertParams {
    /// Slug del episodio ante el que insertar.
    pub before: String,
    /// Título del episodio nuevo.
    pub title: String,
    /// Slug kebab-case (opcional).
    pub slug: Option<String>,
    /// Fecha del slot (debe coincidir con la de `before`).
    pub date: Option<String>,
    /// Previsualizar sin escribir.
    pub dry_run: bool,
}

/// Desplazamiento de un episodio (fecha_from → fecha_to).
struct Shift {
    slug: Option<String>,
    title: String,
    number: Option<u32>,
    date_from: String,
    date_to: String,
}

impl Shift {
    /// Identificación para el informe de texto: el slug si lo hay; en su
    /// defecto, el título (con el número delante si lo tuviera).
    fn label(&self) -> String {
        if let Some(slug) = &self.slug {
            return slug.clone();
        }
        match self.number {
            Some(number) => format!("#{number} \"{}\"", self.title),
            None => format!("\"{}\"", self.title),
        }
    }
}

/// Ejecuta `insert`.
pub fn run(
    ctx: &Ctx<'_>,
    params: &InsertParams,
    json_mode: bool,
) -> Result<Rendered, PodtrackError> {
    let tracker = ctx.tracker;

    // Buscar el índice del objetivo por slug.
    let target_index = tracker
        .episodes
        .iter()
        .position(|e| e.slug.as_ref().is_some_and(|s| s.as_str() == params.before))
        .ok_or_else(|| PodtrackError::EpisodeNotFound {
            target: params.before.clone(),
        })?;

    // Error si el objetivo es un episodio publicado.
    if tracker.episodes[target_index].status == Status::Published {
        return Err(PodtrackError::InsertBeforePublished {
            target: params.before.clone(),
        });
    }

    let slot_date = tracker.episodes[target_index].date.to_iso();
    let provided = params.date.as_deref().filter(|d| !d.is_empty());
    if let Some(date) = provided
        && *date != slot_date
    {
        return Err(PodtrackError::InsertDateMismatch {
            date: date.to_string(),
            before: params.before.clone(),
            slot: slot_date.clone(),
        });
    }
    let new_date = provided.map_or_else(|| slot_date.clone(), ToString::to_string);

    // Episodios desplazados: los de fecha conocida en el slot o posterior
    // (incluido el objetivo, que ocupa exactamente el slot). Cada uno avanza un
    // slot desde su propia fecha. Solo se desplazan fechas, nunca números.
    let mut shift_indices: Vec<usize> = Vec::new();
    if !tracker.episodes[target_index].date.is_no_date() {
        for (index, ep) in tracker.episodes.iter().enumerate() {
            if !ep.date.is_no_date() && ep.date.to_iso() >= slot_date {
                shift_indices.push(index);
            }
        }
    }

    let mut shifts = Vec::new();
    for &index in &shift_indices {
        let date_from = tracker.episodes[index].date.to_iso();
        let date_to = next_slot(parse_iso(&date_from)?)
            .format("%Y-%m-%d")
            .to_string();
        let episode = &tracker.episodes[index];
        shifts.push(Shift {
            slug: episode.slug.as_ref().map(|s| s.as_str().to_string()),
            title: episode.title.clone(),
            number: episode.number,
            date_from,
            date_to,
        });
    }

    let new_episode = Episode {
        number: None,
        slug: match params.slug.as_deref().filter(|s| !s.is_empty()) {
            Some(slug) => Some(Slug::parse(slug)?),
            None => {
                let derived = slugify(&params.title);
                if derived.is_empty() {
                    None
                } else {
                    Some(Slug::parse(&unique_slug(
                        tracker
                            .episodes
                            .iter()
                            .filter_map(|e| e.slug.as_ref().map(Slug::as_str)),
                        &derived,
                    ))?)
                }
            }
        },
        season: tracker.episodes[target_index].season,
        date: Date::parse(&new_date),
        title: params.title.trim().to_string(),
        status: Status::Scripted,
    };

    let mut work = tracker.clone();
    for &index in &shift_indices {
        let date_from = work.episodes[index].date.to_iso();
        let date_to = next_slot(parse_iso(&date_from)?)
            .format("%Y-%m-%d")
            .to_string();
        work.episodes[index].date = Date::parse(&date_to);
    }
    work.episodes.push(new_episode.clone());

    if json_mode {
        let shifts_json: Vec<Value> = shifts
            .iter()
            .map(|s| {
                json!({
                    "slug": s.slug,
                    "title": s.title,
                    "number": s.number,
                    "date_from": s.date_from,
                    "date_to": s.date_to,
                })
            })
            .collect();
        // `insert` nunca renombra material: la clave queda, vacía, por contrato.
        let material_json: Vec<Value> = Vec::new();

        if !params.dry_run {
            save_quiet(&ctx.show.tracker, &ctx.show.name, &work)?;
        }
        return Ok(Rendered::stdout(json::insert_document(
            ctx,
            &new_episode,
            shifts_json,
            material_json,
            params.dry_run,
        )));
    }

    let mut out = Vec::new();
    let mut err = Vec::new();
    if params.dry_run {
        out.extend_from_slice(format!("{DRY_RUN_LINE}\n").as_bytes());
    }
    out.extend_from_slice(
        format!(
            "  ✓ Insertar antes de {}: \"{}\"\n",
            params.before,
            params.title.trim()
        )
        .as_bytes(),
    );
    out.extend_from_slice(format!("    Nuevo: sin número  ({new_date})\n").as_bytes());
    for shift in &shifts {
        out.extend_from_slice(
            format!(
                "      {}: {} → {}\n",
                shift.label(),
                shift.date_from,
                shift.date_to
            )
            .as_bytes(),
        );
    }

    if !params.dry_run {
        save_tracker(&ctx.show.tracker, &ctx.show.name, &work, &mut out, &mut err)?;
    }

    Ok(Rendered::new(
        crate::commands::bytes_to_string(out),
        crate::commands::bytes_to_string(err),
    ))
}
