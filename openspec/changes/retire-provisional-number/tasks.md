# Tasks

## 0. Prerrequisito

- [x] 0.1 Confirmar que la base es `development` con el árbol limpio y la suite en verde; anotar el recuento de tests actual como referencia. Verificación: `git status --porcelain` vacío y `just check-all` en verde antes de tocar nada.

## 1. RED (pruebas que fallan primero)

- [x] 1.1 `tests/unnumber.rs` (**nuevo**): escenarios del delta `unnumber` (anula no publicados, respeta publicados, idempotencia, `--dry-run` no escribe, informe por episodio). Verificación: los tests nuevos fallan al no existir el subcomando, y los previos siguen verdes.
- [x] 1.2 Modelo/orden (`tests/parity_read.rs` y unitarios): un no publicado presenta `number: null`; el desempate con fechas iguales es la posición de lista. Verificación: los tests codifican el comportamiento nuevo y fallan antes de implementar.
- [x] 1.3 `next`: sin «Siguiente episodio» provisional, solo el autoritativo. Verificación: test en `tests/parity_read.rs` que falla con la implementación actual.
- [x] 1.4 `add`: la forma sin número no asigna número y `add <num> "<título>"` deja de aceptarse. Verificación: tests que fallan antes del cambio.
- [x] 1.5 `insert`: apunta por `slug`, desplaza solo fechas, rechaza insertar antes de un publicado, y no renombra material nunca. Verificación: tests que fallan antes del cambio.
- [x] 1.6 `status`/`list`/`list-range`/`neighborhood`: la marca `*` y su leyenda nuevas, y ningún número provisional. Verificación: tests que fallan antes del cambio.
- [x] 1.7 Medir el RED: ejecutar `cargo test --locked` y confirmar que los tests nuevos fallan por la feature ausente y que el resto siguen verdes. Verificación: salida de `cargo test` adjunta a la tarea.

## 2. GREEN (implementación mínima)

- [x] 2.1 `src/model.rs` y `src/tracker.rs`: retirar `next_free_number`; dejar el modelo con `number: null` para no publicados y el desempate por posición. Verificación: unitarios del modelo y de orden en verde.
- [x] 2.2 `src/commands/add.rs`: sin número (ni posicional ni asignado); `slug` derivado del título. Verificación: tests de `add` en verde.
- [x] 2.3 `src/commands/insert.rs`: objetivo por `slug`, desplazamiento solo de fechas, error ante un publicado, sin renombrado de material nunca. Verificación: tests de `insert` en verde.
- [x] 2.4 `src/commands/next.rs` y `src/commands/status.rs`: retirar el hueco provisional; conservar el autoritativo y la ventana sin provisionales. Verificación: tests de `next`/`status` en verde.
- [x] 2.5 `src/commands/list.rs` y `src/commands/neighborhood.rs`: leyenda `* sin número (se fija al publicar)`, sin número provisional. Verificación: tests de `list`/`list-range`/`neighborhood` en verde.
- [x] 2.6 `src/commands/unnumber.rs` (**nuevo**), `src/main.rs` y `src/commands/mod.rs`: subcomando `unnumber` con `--dry-run` y `--json`. Verificación: `tests/unnumber.rs` en verde.
- [x] 2.7 `src/json.rs`: `status --json` con `next_to_publish.number: null` admitido y documento de `unnumber`. Verificación: `tests/json_output.rs` y `tests/write_json.rs` en verde.
- [x] 2.8 `src/completions.rs`: el `target`/`--before` de `insert` pasa a `slug`. Verificación: `tests/completions.rs` en verde si aplica.

## 3. REFACTOR y paridad

- [x] 3.1 Declarar y justificar las exclusiones del golden en `tests/parity_oracle.rs` y `tests/parity_write_oracle.rs` (casos `next`, `list`, `list-range`, `add`, `insert`); añadir el manifiesto legible de divergencia. Verificación: `git status --porcelain tests/golden/` vacío y paridad en verde.
- [x] 3.2 `cargo fmt --all`, `cargo clippy --all-targets -- -D warnings` y `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps` limpios. Verificación: los tres comandos sin salida de error.
- [x] 3.3 Sin `unwrap()`/`expect()`/`panic!()` nuevos en los caminos tocados. Verificación: revisión y clippy en verde.

## 4. Verificación y cierre

- [x] 4.1 `just check-all` en verde, con los tests previos intactos salvo las exclusiones declaradas. Verificación: recuento y salida de la suite.
- [x] 4.2 `docs/DEFINITION.md` §4.2/§5/§6 alineado (un no publicado sin número; `add` sin número; `insert` por slug; leyenda nueva). Verificación: lectura de las tres secciones.
- [x] 4.3 `just spec-validate retire-provisional-number` en estricto. Verificación: `Change 'retire-provisional-number' is valid`.

## 5. Limpieza de datos reales (tras la release)

- [ ] 5.1 `unnumber --dry-run` sobre el tracker real; revisar que los 23 no publicados (`#869`–`#892`) pasan a `null` y que ningún publicado se toca. Verificación: salida de la previsualización.
- [ ] 5.2 Aplicar `unnumber`; confirmar 0 cambios en una segunda pasada (idempotencia). Verificación: dos ejecuciones y `.yaml.bak` presente.