//! `unnumber` — cirugía: anula el `number` de los no publicados, respeta los publicados.

mod common;

use common::{B4_YAML, Fixture, read_tracker, run_ok};
use std::fs;

#[test]
fn unnumber_anula_no_publicados_respeta_publicados() {
    let fx = Fixture::new(B4_YAML, "demo", "Show de prueba");
    let out = run_ok(&fx, &["unnumber"]);

    // Los no publicados (#101, #102) deben quedar con number: null
    let tracker = read_tracker(&fx);
    assert!(tracker.contains("number: null"), "tracker:\n{tracker}");
    // Los publicados (#100) deben conservar su número
    assert!(tracker.contains("number: 100"), "tracker:\n{tracker}");

    // Salida por episodio y resumen
    assert!(out.contains("101"), "falta #101 en salida: {out}");
    assert!(out.contains("102"), "falta #102 en salida: {out}");
    assert!(
        out.contains("provisional-uno"),
        "falta slug provisional-uno: {out}"
    );
    assert!(
        out.contains("provisional-dos"),
        "falta slug provisional-dos: {out}"
    );
    assert!(out.contains("Total: 2"), "falta total en resumen: {out}");
}

#[test]
fn unnumber_sin_provisionales_no_escribe_idempotente() {
    let yaml = "\
season: 9
season_start: 2026-09-01
episode_duration_minutes: 25
publish_days: [Monday, Thursday]

episodes:
  - number: 100
    slug: publicado
    season: 9
    date: 2026-09-03
    title: \"Publicado\"
    status: published
  - number: null
    slug: sin-numero
    season: 9
    date: 2026-09-07
    title: \"Sin número\"
    status: scripted
";
    let fx = Fixture::new(yaml, "demo", "Show de prueba");
    let before = read_tracker(&fx);
    let out = run_ok(&fx, &["unnumber"]);

    // No debe escribir ni crear .bak
    assert_eq!(read_tracker(&fx), before, "tracker alterado: {out}");
    assert!(
        !fx.root.join("podcast-tracker.yaml.bak").exists(),
        "se creó .bak"
    );
    assert!(
        out.contains("no había nada que anular") || out.contains("0"),
        "salida inesperada: {out}"
    );
}

#[test]
fn unnumber_dry_run_no_escribe() {
    let fx = Fixture::new(B4_YAML, "demo", "Show de prueba");
    let before = read_tracker(&fx);
    let out = run_ok(&fx, &["unnumber", "--dry-run"]);

    // Tracker inalterado
    assert_eq!(read_tracker(&fx), before, "tracker alterado en dry-run");
    assert!(
        !fx.root.join("podcast-tracker.yaml.bak").exists(),
        "se creó .bak en dry-run"
    );

    // Debe mostrar la previsualización
    assert!(
        out.contains("101") && out.contains("102"),
        "falta previsualización: {out}"
    );
}

#[test]
fn unnumber_segunda_pasada_idempotente() {
    let fx = Fixture::new(B4_YAML, "demo", "Show de prueba");
    let _ = run_ok(&fx, &["unnumber"]);
    let after_first = read_tracker(&fx);

    // Borrar el .bak creado en la primera pasada para verificar que
    // la segunda pasada no crea uno nuevo.
    let bak_path = fx.root.join("podcast-tracker.yaml.bak");
    let _ = std::fs::remove_file(&bak_path);

    let out = run_ok(&fx, &["unnumber"]);
    let after_second = read_tracker(&fx);

    assert_eq!(
        after_first, after_second,
        "segunda pasada cambió el tracker"
    );
    assert!(!bak_path.exists(), "se creó .bak en segunda pasada");
    assert!(
        out.contains("no había nada que anular") || out.contains("0"),
        "salida inesperada: {out}"
    );
}

#[test]
fn unnumber_backup_atomico() {
    let fx = Fixture::new(B4_YAML, "demo", "Show de prueba");
    let before_content = read_tracker(&fx);

    let _ = run_ok(&fx, &["unnumber"]);

    // Backup existe y tiene el contenido previo
    let bak = fx.root.join("podcast-tracker.yaml.bak");
    assert!(bak.exists(), "falta .bak");
    let bak_content = fs::read_to_string(&bak).expect("read bak");
    assert_eq!(bak_content, before_content, "backup no coincide");

    // Tracker escrito atómicamente (no temporal)
    assert!(
        !fs::read_dir(&fx.root)
            .unwrap()
            .flatten()
            .any(|e| e.file_name().to_string_lossy().ends_with(".tmp")),
        "quedó temporal .tmp"
    );
}

#[test]
fn unnumber_json_action_unnumber_changes_lista() {
    let fx = Fixture::new(B4_YAML, "demo", "Show de prueba");
    let out = run_ok(&fx, &["unnumber", "--json"]);
    let doc: serde_json::Value = serde_json::from_str(&out).expect("JSON válido");

    assert_eq!(doc["schema_version"], 1);
    assert_eq!(doc["show"], "demo");
    assert_eq!(doc["action"], "unnumber");
    assert_eq!(doc["dry_run"], false);

    let changes = doc["changes"].as_array().expect("changes array");
    assert_eq!(changes.len(), 2, "debe haber 2 cambios: {changes:?}");

    for change in changes {
        // Cada entrada es el episodio ya limpio (forma estándar) más `old_number`.
        let obj = change.as_object().expect("change como objeto episodio");
        for key in [
            "number",
            "slug",
            "season",
            "date",
            "title",
            "status",
            "old_number",
        ] {
            assert!(obj.contains_key(key), "falta clave {key}: {change}");
        }
        assert!(change["number"].is_null(), "number debe ser null: {change}");
        assert!(change["slug"].is_string(), "slug debe estar: {change}");
        // Solo no publicados (en B4_YAML, ambos provisionales son `scripted`)
        assert_eq!(change["status"], "scripted", "status: {change}");
        assert!(
            change["old_number"].is_i64(),
            "old_number debe conservar el retirado: {change}"
        );
    }
    let old_numbers: Vec<i64> = changes
        .iter()
        .filter_map(|c| c["old_number"].as_i64())
        .collect();
    assert_eq!(old_numbers, vec![101, 102], "old_number por cambio");
}

#[test]
fn unnumber_dry_run_json_marca_dry_run_true() {
    let fx = Fixture::new(B4_YAML, "demo", "Show de prueba");
    let out = run_ok(&fx, &["unnumber", "--dry-run", "--json"]);
    let doc: serde_json::Value = serde_json::from_str(&out).expect("JSON válido");

    assert_eq!(doc["action"], "unnumber");
    assert_eq!(doc["dry_run"], true);

    // Tracker inalterado
    let tracker = read_tracker(&fx);
    assert!(
        tracker.contains("number: 101") && tracker.contains("number: 102"),
        "tracker escrito en dry-run"
    );
    assert!(
        !fx.root.join("podcast-tracker.yaml.bak").exists(),
        "se creó .bak en dry-run"
    );
}

#[test]
fn unnumber_subcomando_existe_ok() {
    // El subcomando `unnumber` ya está implementado.
    let fx = Fixture::new(B4_YAML, "demo", "Show de prueba");
    let out = run_ok(&fx, &["unnumber"]);
    assert!(
        out.contains("No había nada que anular") || out.contains("0"),
        "salida inesperada: {out}"
    );
}
