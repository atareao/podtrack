# Design

## Context

Ver `proposal.md` — Why. Estado actual relevante: `Episode.number: Option<u32>`; `next_free_number` (máximo de **todos** los números + 1) alimenta `add` y el «hueco provisional» de `next`; `insert` localiza el objetivo por `number == before` y desplaza `number + 1` y un *slot* de fecha a todos los `>= before`, renombrando material con `plan_number_renames`; `status`/`list` marcan los no publicados con `*` más la leyenda «número provisional (se fija al publicar)»; `neighborhood` es estrictamente numérico. La paridad de lectura ya admite **exclusión por caso** (`assert_parity(&fx, golden, &["…"])`, con `status` ya omitido por el change `status-upcoming-window`), documentada en `tests/parity_oracle.rs`.

Restricciones: `tests/golden/**` es solo-lectura (no se regenera, ningún test lo escribe); ningún test toca `/data/notas`; `cargo clippy -D warnings` y el contrato de salida están congelados; las escrituras hacen `.yaml.bak` y son atómicas.

## Goals / Non-Goals

**Goals:**
- Un episodio no publicado nunca tiene número, en texto y en `--json`, en cualquier superficie.
- Reordenar (`insert`, `move`) no toca números de publicados; `insert` nunca renombra material.
- Una cirugía `unnumber` que limpia el provisional existente, idempotente y previsualizable.
- El golden queda intacto; la divergencia se declara de forma legible.

**Non-Goals:**
- Migrar `la-era-de-las-distros` de layout numérico a slug.
- Renombrar la variable `COMPLETE` → `PODTRACK_COMPLETE`.
- Reintroducir una vía de importación con número explícito.

## Decisions

**D1 — El no publicado no tiene número.** `add`/`insert` no asignan número; `publish` es el único que estampa `max(publicados) + 1`. Alternativa considerada: mantener el provisional «informativo» y solo impedir el desplazamiento (rechazada: perpetúa la dualidad número autoritativo/provisional que causa la fricción, y contradice `episode-identity`).

**D2 — `insert` apunta por `slug` y desplaza solo fechas.** Se retira la búsqueda por `number == before`; el objetivo es un `slug` y el desplazamiento es de *slots* de fecha (`next_slot`) para los episodios con fecha posterior. Insertar antes de un publicado es error (los números están congelados y no se reutilizan). Alternativa considerada: conservar `insert --before <num>` limitado a no publicados (rechazada: obligaría a numerar los no publicados, justo lo que se retira).

**D3 — `insert` nunca renombra material.** `insert` no planifica ni aplica renombrados de material en ningún layout: ni slug-based ni numérico. La carpeta de material se sigue resolviendo por el número/slug del episodio (sin cambios), así que el tracker y el material quedan siempre consistentes. La migración de layout/renumeración de material sigue siendo responsabilidad exclusiva de `migrate-material`/`rename-material`. Alternativa considerada: renombrar solo cuando el `dir` renderizado contenía un token numérico (rechazada: podía desincronizar tracker y material y acoplaba `insert` a la plantilla; la cirugía de layout ya tiene sus propios comandos).

**D4 — Orden: desempate por posición de lista.** Con fechas iguales, el orden es la posición del episodio en la lista del tracker (estable). Alternativa considerada: ordenar por `slug` como desempate (rechazada: el slug no es un orden natural del calendario y alteraría el golden de `list`, que ordena por fecha).

**D5 — La marca `*` se conserva, cambia la leyenda.** `*` sigue distinguiendo a los no publicados, pero la leyenda pasa a `* sin número (se fija al publicar)`. Alternativa considerada: quitar la marca y la leyenda (rechazada: se pierde el distintivo visual de «no publicado» en listados).

**D6 — Divergencia declarada frente al golden.** Se generaliza el mecanismo de exclusión por caso de los tests de paridad (lista nombrada y justificada por test) y se añade un manifiesto legible; el golden **no se modifica**. Alternativa considerada: regenerar el golden (prohibido por el contrato del repo).

**D7 — `next_free_number` se retira.** `next` conserva solo el número autoritativo; `status` deja de ofrecer «hueco para uno nuevo».

**D8 — El subcomando se llama `unnumber`.** Verbo de la familia de cirugías (`backfill-slugs`, `migrate-material`), en kebab-free minúsculas.

## Risks / Trade-offs

- **[Romper el golden de lectura (`next`, `list`, `list-range`, `status`) y de escritura (`add`, `insert`)]** → exclusión nombrada y justificada por caso en los tests de paridad + manifiesto legible; los tests propios (`tests/parity_read.rs`, `tests/write_json.rs`) se actualizan a mano. El golden permanece intacto.
- **[Consumidores/agentes que dependen del número provisional]** → `unnumber --dry-run` antes de aplicar; el cambio se documenta en el SRS y en el CHANGELOG de la release.
- **[`add <num>` desaparece (BREAKING)]** → se anota explícitamente en el SRS y el CHANGELOG.
- **[Layout numérico legacy]** → `insert` no toca material; `renumber`/`rename-material` (y `migrate-material`) siguen disponibles para la cirugía de layout/renumeración.

## Migration Plan

1. Implementar y verificar (TDD: RED → GREEN → REFACTOR), golden intacto.
2. Release con bump mayor (BREAKING).
3. Limpieza de datos reales: `unnumber --dry-run` sobre el tracker real, revisión humana, y aplicación → los 23 no publicados quedan en `null`. Segunda pasada = 0 cambios (idempotente).
4. Rollback: cada escritura conserva `<tracker>.yaml.bak`; restaurar ese fichero revierte el `unnumber`.