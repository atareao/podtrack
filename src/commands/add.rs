//! `add` — alta de un episodio `scripted` (sin número, slug derivado).

use crate::commands::{Ctx, Rendered, bytes_to_string, save_quiet};
use crate::error::PodtrackError;
use crate::json;
use crate::model::{Date, Episode, Slug, Status, slugify, unique_slug, weekday_es};
use crate::tracker::{calc_next_date, save_tracker};

use chrono::Datelike;

/// Parámetros de `add`.
#[derive(Debug, Clone)]
pub struct AddParams {
    /// Título del episodio.
    pub title: String,
    /// Fecha de publicación (`YYYY-MM-DD`); por defecto, la siguiente publicable.
    pub date: Option<String>,
    /// Temporada; por defecto, la actual.
    pub season: Option<u16>,
    /// Slug kebab-case explícito (si falta, se deriva del título).
    pub slug: Option<String>,
}

/// Interpreta los posicionales de `add`: solo título.
///
/// Acepta `add "<título>"`. Un posicional numérico no se interpreta como número
/// (spec `retire-provisional-number`): si se pasan varios posicionales se tratan
/// como parte del título.
pub fn parse_add_positionals(items: &[String]) -> Result<String, PodtrackError> {
    match items {
        [] => Err(PodtrackError::Usage {
            usage: "add \"<título>\".".to_string(),
        }),
        [only] => Ok(only.clone()),
        _ => Ok(items.join(" ")),
    }
}

/// Ejecuta `add`.
pub fn run(ctx: &Ctx<'_>, params: &AddParams, json_mode: bool) -> Result<Rendered, PodtrackError> {
    let tracker = ctx.tracker;

    let ep_date = match params.date.as_deref().filter(|d| !d.is_empty()) {
        Some(date) => date.to_string(),
        None => calc_next_date(tracker).format("%Y-%m-%d").to_string(),
    };
    let season = params.season.filter(|s| *s != 0).unwrap_or(tracker.season);

    let slug = match params.slug.as_deref().filter(|s| !s.is_empty()) {
        Some(explicit) => Some(Slug::parse(explicit)?),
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
    };

    let new_episode = Episode {
        number: None,
        slug,
        season,
        date: Date::parse(&ep_date),
        title: params.title.trim().to_string(),
        status: Status::Scripted,
    };

    let mut work = tracker.clone();
    work.episodes.push(new_episode.clone());

    if json_mode {
        save_quiet(&ctx.show.tracker, &ctx.show.name, &work)?;
        return Ok(Rendered::stdout(json::add_document(ctx, &new_episode)));
    }

    let mut out = Vec::new();
    let mut err = Vec::new();
    save_tracker(&ctx.show.tracker, &ctx.show.name, &work, &mut out, &mut err)?;

    let fecha_str = match Date::parse(&ep_date) {
        Date::Known(day) => format!("{ep_date} ({})", weekday_es(day.weekday())),
        _ => ep_date.clone(),
    };
    out.extend_from_slice(
        format!(
            "  ✓ Episodio añadido:\n    Título:  \"{}\"\n    Fecha:   {fecha_str}\n    Estado:  📝 scripted\n",
            params.title
        )
        .as_bytes(),
    );

    Ok(Rendered::new(bytes_to_string(out), bytes_to_string(err)))
}
