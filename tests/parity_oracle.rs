//! Guardián de paridad congelada: compara, comando a comando, la salida del
//! binario con el **golden congelado** (`tests/golden/parity_oracle/*.json`)
//! sobre el **mismo fixture** (texto + exit codes).
//!
//! El golden se grabó **una sola vez** con el oráculo recuperado del histórico de
//! `~/.agents` (commit `c70287f^`), que ya no existe: el oráculo es el **origen**
//! del golden, no el contrato vivo. La paridad **no es en vivo** y el golden **no
//! se regenera solo** ni se generó nunca desde el binario; es evidencia histórica y
//! candado contra regresiones.

mod common;

use std::path::Path;
use std::process::Command;

use common::{Fixture, MINI_YAML, MINI_YAML_V2};

struct Outcome {
    code: i32,
    stdout: String,
    stderr: String,
}

fn run_podtrack(fx: &Fixture, harness_dir: &Path, args: &[&str]) -> Outcome {
    let output = Command::new(env!("CARGO_BIN_EXE_podtrack"))
        .args(args)
        .env("PODTRACK_SHOWS_DIR", &fx.shows)
        .env("PODTRACK_SHOW", &fx.slug)
        .env("HOME", harness_dir)
        .env_remove("XDG_CONFIG_HOME")
        .env_remove("COMPLETE")
        .output()
        .expect("podtrack");
    Outcome {
        code: output.status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
    }
}

/// Especificaciones deterministas (sin dependencia del reloj de pared).
// `status` se omite a propósito desde el change `status-upcoming-window`:
// su ventana final diverge del oráculo por diseño (último publicado + 7 próximos
// en vez de los 8 últimos por parrilla). El resto de comandos siguen en paridad.
//
// `get 100` y `get 101` se omiten **solo en el test del fixture `mini`** desde
// `close-the-port`: el binario imprime `Slug:` y `Ruta:` desde el change archivado
// `2026-10-25-get-shows-slug-and-path` (commit `c7a15e9`) y el oráculo recuperado
// (`c70287f^`) no lo hacía. Esas dos líneas están cubiertas a mano en
// `tests/parity_read.rs` (líneas 154-275). La matriz es una **constante compartida**
// con el fixture `v2`, donde `get 100`/`get 101` **sí están en paridad** (allí esos
// episodios no existen y la salida es «no encontrado»), así que la exclusión se pasa
// por test a `assert_parity` en vez de quitar entradas de `SPECS`.
//
// ─── Exclusiones declaradas para change `retire-provisional-number` ───
// Los siguientes casos divergen DELIBERADAMENTE del golden porque el cambio de
// producto retira el número provisional de los no publicados. El golden NO se
// toca (evidencia histórica); la divergencia se declara nombrando el caso (argv
// unido por espacios) y justificándola aquí. La exclusión real se aplicará en
// fase GREEN cuando la infraestructura de test compare por `label` en vez de índice.
// Cambio: un no publicado tiene `number: null` (no provisional), leyenda
// `* sin número (se fija al publicar)`, y `next` solo informa del autoritativo.
//
// `next`: salida completamente distinta (no hay "Siguiente episodio" provisional).
// `list`, `list --status published`, `list --season 8 --last 2`: nueva leyenda y
// sin números provisionales (los no publicados muestran `—*`).
// `list-range 100 102`: misma divergencia que `list`.
const SPECS: &[&[&str]] = &[
    &["next"],
    &["list"],
    &["list", "--status", "published"],
    &["list", "--season", "8", "--last", "2"],
    &["list-range", "100", "102"],
    &["get", "100"],
    &["get", "101"],
    &["get", "999"],
    &["where", "100"],
    &["where", "no-existe"],
];

/// Casos excluidos de la paridad por `retire-provisional-number` (justificación inline).
/// Formato: `"argv unido por espacios" // motivo (referencia al change)`.
/// NO se usan aún en `assert_parity` porque la infraestructura compara por índice;
/// se aplicarán en fase GREEN tras adaptar `assert_parity` para buscar por `label`.
const EXCLUDED_RETIRE_PROVISIONAL: &[&str] = &[
    "next",                    // `next` ya no muestra hueco provisional, solo «Próximo a publicar»
    "list", // nueva leyenda `* sin número (se fija al publicar)`, sin provisionales
    "list --status published", // idem (aunque filtra, la leyenda cambia si hay no publicados en el tracker)
    "list --season 8 --last 2", // idem
    "list-range 100 102",      // idem
];

fn assert_parity(fx: &Fixture, golden: &str, excluded: &[&str]) {
    // La matriz de este test es `SPECS` menos los escenarios excluidos (por etiqueta, el
    // `argv` unido por espacios): se busca el golden por etiqueta, no por índice.
    // Esto permite excluir casos adicionales sin romper los índices del golden.
    let specs: Vec<&[&str]> = SPECS
        .iter()
        .copied()
        .filter(|spec| !excluded.contains(&spec.join(" ").as_str()))
        .collect();

    // Cargar el golden una vez y buscar por etiqueta.
    let golden_file = common::golden::read(golden);

    for spec in specs.iter() {
        let label = spec.join(" ");
        let expected = golden_file
            .cases
            .iter()
            .find(|case| case.label == label)
            .unwrap_or_else(|| panic!("golden {golden} sin caso con etiqueta '{label}'"));
        let actual = run_podtrack(fx, fx.dir.path(), spec);
        expected.assert_outcome(fx.dir.path(), actual.code, &actual.stdout, &actual.stderr);
    }
}

#[test]
fn paridad_oraculo_fixture_mini() {
    let fx = Fixture::new(MINI_YAML, "demo", "Show de prueba");
    let mut excluded = vec!["get 100", "get 101"];
    excluded.extend(EXCLUDED_RETIRE_PROVISIONAL.iter().copied());
    assert_parity(&fx, "parity_oracle/paridad_oraculo_fixture_mini", &excluded);
}

#[test]
fn paridad_oraculo_fixture_v2() {
    let fx = Fixture::new(MINI_YAML_V2, "demo", "Show de prueba");
    assert_parity(
        &fx,
        "parity_oracle/paridad_oraculo_fixture_v2",
        EXCLUDED_RETIRE_PROVISIONAL,
    );
}
