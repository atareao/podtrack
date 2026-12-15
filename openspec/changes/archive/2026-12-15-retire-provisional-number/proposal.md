# Proposal

## Why

El binario conserva el **número provisional** de los episodios no publicados como rasgo permanente (`docs/DEFINITION.md` §4.2/§5, capacidad `tracker-write`), pero la spec de dominio ya fundida `episode-identity` lo definió como una **concesión temporal de la ventana de migración**: un episodio no publicado SHALL tener `number: null`. Ese provisional es hoy la raíz de la fricción: `insert` desplaza `number + 1` a todos los no publicados y, en layouts numéricos, renombra su material; el tracker real (`/data/notas/Podcasts/guiones/podcast-tracker.yaml`) arrastra **23 provisionales `#869`–`#892`**. Reordenar se ha vuelto cirugía.

## What Changes

1. **BREAKING** — Modelo: un episodio no publicado SIEMPRE tiene `number: null`. Solo `publish` estampa `max(publicados) + 1` y lo congela. Ninguna otra superficie asigna número a un no publicado.
2. **BREAKING** — `add` deja de aceptar y de asignar número: la forma `add <num> "<título>"` desaparece; queda `add "<título>"`.
3. **BREAKING** — `insert` apunta por `slug` (no por número) y desplaza **solo fechas**; nunca toca números (están congelados). Insertar antes de un **publicado** SHALL ser un error. `insert` NO renombra material nunca (la migración de layout sigue siendo `migrate-material`/`rename-material`).
4. `next` pierde el «hueco provisional»; conserva solo el número autoritativo («Próximo a publicar»).
5. `status`, `list`, `list-range` y `neighborhood`: la marca `*` pasa a significar «sin número (se fija al publicar)»; ningún no publicado muestra un número provisional.
6. **Nuevo** subcomando `unnumber`: cirugía que anula el `number` de **todos** los episodios no publicados, con `--dry-run`, idempotente y con informe por episodio. Incluye la limpieza real de los 23 provisionales existentes.
7. Orden de la parrilla: desempate por **posición en la lista del tracker** (ya no por número).
8. `renumber` y `rename-material` se mantienen como cirugía **legacy** para shows con layout numérico (p. ej. `la-era-de-las-distros`).
9. **Nuevo** contrato del registro de divergencia frente al golden congelado: los casos superados por decisión se excluyen **nombrados y justificados**; el golden **no se reescribe**.
10. SRS (`docs/DEFINITION.md` §4.2, §5, §6) alineado con la spec de dominio.

## Capabilities

### New Capabilities
- `unnumber`: el subcomando de cirugía que retira el `number` a todos los episodios no publicados, con previsualización, idempotencia e informe por episodio.
- `parity-golden-divergence`: el contrato del registro de divergencias declaradas del golden congelado (exclusión nombrada y justificada de casos superados por decisión, sin reescribir el golden).

### Modified Capabilities
- `tracker-store`: modelo y orden — un no publicado sin número; desempate por posición de lista.
- `tracker-write`: `add` sin número; `insert` por slug y solo fechas.
- `tracker-read`: `next`, `status`, `list`, `list-range` y `neighborhood` sin número provisional.
- `json-output`: `status --json` admite `next_to_publish.number: null`; documento de `unnumber --json`.

## Impact

- `src/model.rs`, `src/tracker.rs` (se retira `next_free_number`), `src/commands/{add,insert,next,status,list,neighborhood}.rs`, `src/commands/unnumber.rs` (**nuevo**), `src/main.rs`, `src/json.rs`, `src/completions.rs` (el `target` de `insert`).
- `tests/`: `parity_read.rs`, `parity_oracle.rs`, `parity_write_oracle.rs` y `tests/unnumber.rs` (**nuevo**).
- `tests/golden/**`: **solo lectura**; se declaran y excluyen casos, no se reescriben.
- `docs/DEFINITION.md` §4.2/§5/§6.
- **BREAKING**: el contrato de invocación de `add` e `insert` cambia → bump mayor en `0.x`.