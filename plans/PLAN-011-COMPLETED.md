# PLAN-011 — Retirar el número provisional de los no publicados

> Testigo de la sesión del **2026-12-15**. Abre y cierra el trabajo de «los podcast que no están
> publicados no tengan número asignado» + «quitar el número a todos los que no están publicados
> para evitar los líos y problemas actuales».
>
> Issue: #39. Change: `retire-provisional-number` (archivado como
> `2026-12-15-retire-provisional-number`).

## 0. Estado de partida

| Dato | Valor |
|---|---|
| Rama base | `development` @ `d809742`, árbol limpio |
| Versión | `0.7.0` (release v1.0.0 publicada al cerrar; bump mayor por BREAKING) |
| Suite | 385 passed / 0 failed (antes) → 413 passed / 0 failed (después) |
| Dolor real | 23 episodios no publicados con provisionales `#869`–`#892` en `/data/notas/Podcasts/guiones/podcast-tracker.yaml` |

## 1. Decisiones (D1–D8, aprobadas)

- D1: no publicado ⇒ `number: null` siempre; solo `publish` numera.
- D2: `add` sin número (forma `add <num> "<título>"` desaparece). **BREAKING**.
- D3: `insert --before <slug>` desplaza **solo fechas**; rechaza insertar antes de un publicado;
  **nunca renombra material** (la carpeta sigue resolviéndose por número/slug sin cambios).
- D4: orden por fecha; desempate por **posición de lista**.
- D5: marca `*` conservada; leyenda `* sin número (se fija al publicar)`.
- D6: golden congelado; divergencia declarada por caso nombrado y justificado.
- D7: `next` solo informa del autoritativo; `next_free_number` retirado.
- D8: subcomando nuevo `unnumber` (idempotente, `--dry-run`, `--json`).

## 2. Entrega

- Modelo/CLI: `add` sin número; `insert` por slug (solo fechas); `next`/`status`/`list`/`neighborhood`
  sin provisionales; `unnumber`; completado de `insert --before` por slug.
- SRS §4.2/§4.3/§5/§6 y specs alineados.
- Auditoría: 2 mayores + 3 menores corregidos (insert sin renombrado de material; `unnumber --json`
  con objeto episodio + `old_number`; shifts con episodios sin slug; completado cableado).
- Verificación: `just check-all` 413 passed / 0 failed; `just spec-validate` válido; golden intacto.

## 3. Limpieza de datos reales (tarea 5)

- [x] 5.1 `unnumber --dry-run` sobre el tracker real: detecta exactamente los 23 provisionales
  `#869`–`#892` (el 872 ya estaba en null).
- [ ] 5.2 Aplicar `unnumber` sobre `/data/notas/Podcasts/guiones/podcast-tracker.yaml` **previa
  confirmación explícita del usuario** (escritura fuera del repo). Segunda pasada = 0 cambios.

## 4. Cierre

- PR #40 (feature) → development: fusionado (CI verde).
- PR #41 (release) → main: fusionado; **v1.0.0** publicada en GitHub (bump mayor por BREAKING).
- Change archivado y specs fundidas.
