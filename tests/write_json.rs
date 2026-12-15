//! `json-output` (escrituras) — documentos versionados de los comandos de
//! escritura y `--dry-run --json`.

mod common;

use common::{B4_YAML, Fixture, MINI_YAML};
use serde_json::Value;

fn parse(out: &str) -> Value {
    serde_json::from_str(out).unwrap_or_else(|e| panic!("JSON inválido: {e}\n{out}"))
}

#[test]
fn publish_json_expone_el_numero_estampado() {
    let fx = Fixture::new(B4_YAML, "demo", "Show de prueba");
    let out = common::run_ok(&fx, &["publish", "provisional-uno", "--json"]);
    let doc = parse(&out);
    assert_eq!(doc["schema_version"], Value::from(1));
    assert_eq!(doc["show"], Value::from("demo"));
    assert_eq!(doc["action"], Value::from("publish"));
    assert_eq!(doc["episode"]["number"], Value::from(101));
    assert_eq!(doc["episode"]["status"], Value::from("published"));
    assert_eq!(doc["dry_run"], Value::from(false));

    let reloaded = podtrack::tracker::load_tracker(&fx.tracker).expect("reload");
    assert_eq!(
        common::by_slug(&reloaded, "provisional-uno").number,
        Some(101)
    );
}

#[test]
fn dry_run_json_no_escribe_y_marca_previsualizacion() {
    let fx = Fixture::new(B4_YAML, "demo", "Show de prueba");
    let before = std::fs::read(&fx.tracker).expect("read");
    let out = common::run_ok(&fx, &["publish", "provisional-uno", "--json", "--dry-run"]);
    let doc = parse(&out);
    assert_eq!(doc["action"], Value::from("publish"));
    assert_eq!(doc["dry_run"], Value::from(true));
    assert_eq!(std::fs::read(&fx.tracker).expect("read"), before);
    assert!(!fx.root.join("podcast-tracker.yaml.bak").exists());
}

#[test]
fn add_json_emite_la_accion_y_el_episodio() {
    let fx = Fixture::new(MINI_YAML, "demo", "Show de prueba");
    let out = common::run_ok(&fx, &["add", "Cuarto", "--json"]);
    let doc = parse(&out);
    assert_eq!(doc["action"], Value::from("add"));
    // D2 (retire-provisional-number): add no asigna número a no publicados.
    assert!(
        doc["episode"]["number"].is_null(),
        "number debe ser null: {}",
        doc["episode"]
    );
    assert_eq!(doc["episode"]["title"], Value::from("Cuarto"));
    assert_eq!(doc["episode"]["status"], Value::from("scripted"));
    // Sin salida de texto (solo el documento JSON).
    assert!(out.trim_start().starts_with('{'));
    assert!(!out.contains("Tracker actualizado"));
}

#[test]
fn update_json_emite_el_cambio() {
    let fx = Fixture::new(MINI_YAML, "demo", "Show de prueba");
    let out = common::run_ok(&fx, &["update", "101", "--status", "recorded", "--json"]);
    let doc = parse(&out);
    assert_eq!(doc["action"], Value::from("update"));
    assert_eq!(doc["episode"]["status"], Value::from("recorded"));
    assert_eq!(doc["changes"][0]["from"], Value::from("scripted"));
    assert_eq!(doc["changes"][0]["to"], Value::from("recorded"));
}

#[test]
fn update_json_titulo_expone_el_cambio() {
    let fx = Fixture::new(MINI_YAML, "demo", "Show de prueba");
    let out = common::run_ok(&fx, &["update", "101", "--title", "Nuevo título", "--json"]);
    let doc = parse(&out);
    assert_eq!(doc["action"], Value::from("update"));
    assert_eq!(doc["episode"]["title"], Value::from("Nuevo título"));
    assert_eq!(doc["changes"][0]["field"], Value::from("title"));
    assert_eq!(doc["changes"][0]["from"], Value::from("Segundo"));
    assert_eq!(doc["changes"][0]["to"], Value::from("Nuevo título"));
}

#[test]
fn insert_json_expone_desplazamientos_y_material() {
    // D3: insert apunta por slug y el episodio nuevo queda sin número.
    const YAML: &str = "\
season: 9
season_start: 2026-09-01
episode_duration_minutes: 25
publish_days: [Monday, Thursday]

episodes:
  - number: 100
    slug: primero
    season: 9
    date: 2026-09-03
    title: \"Primero\"
    status: published
  - number: null
    slug: segundo
    season: 9
    date: 2026-09-07
    title: \"Segundo\"
    status: scripted
  - number: null
    slug: tercero
    season: 9
    date: 2026-09-10
    title: \"Tercero\"
    status: scripted
";
    let fx = Fixture::new(YAML, "demo", "Show de prueba");
    let out = common::run_ok(
        &fx,
        &[
            "insert", "--before", "segundo", "--title", "X", "--slug", "x-nuevo", "--json",
        ],
    );
    let doc = parse(&out);
    assert_eq!(doc["action"], Value::from("insert"));
    assert!(
        doc["episode"]["number"].is_null(),
        "sin número provisional: {}",
        doc["episode"]
    );
    assert_eq!(doc["episode"]["slug"], Value::from("x-nuevo"));
    assert_eq!(doc["dry_run"], Value::from(false));
    assert!(doc["shifts"].is_array());
}

#[test]
fn move_json_emite_el_cambio_de_fecha() {
    let fx = Fixture::new(MINI_YAML, "demo", "Show de prueba");
    let out = common::run_ok(&fx, &["move", "101", "--date", "2026-09-14", "--json"]);
    let doc = parse(&out);
    assert_eq!(doc["action"], Value::from("move"));
    assert_eq!(doc["changes"][0]["from"], Value::from("2026-09-07"));
    assert_eq!(doc["changes"][0]["to"], Value::from("2026-09-14"));
}

#[test]
fn dry_run_json_de_insert_no_toca_el_disco() {
    // D3: insert apunta por slug.
    const YAML: &str = "\
season: 9
season_start: 2026-09-01
episode_duration_minutes: 25
publish_days: [Monday, Thursday]

episodes:
  - number: 100
    slug: primero
    season: 9
    date: 2026-09-03
    title: \"Primero\"
    status: published
  - number: null
    slug: segundo
    season: 9
    date: 2026-09-07
    title: \"Segundo\"
    status: scripted
";
    let fx = Fixture::new(YAML, "demo", "Show de prueba");
    let before = std::fs::read(&fx.tracker).expect("read");
    let out = common::run_ok(
        &fx,
        &[
            "insert",
            "--before",
            "segundo",
            "--title",
            "X",
            "--json",
            "--dry-run",
        ],
    );
    let doc = parse(&out);
    assert_eq!(doc["action"], Value::from("insert"));
    assert_eq!(doc["dry_run"], Value::from(true));
    assert_eq!(std::fs::read(&fx.tracker).expect("read"), before);
}

// ── Tests RED para retire-provisional-number ────────────────────────────────

/// `add --json`: el episodio creado tiene `number: null` (no número provisional)
#[test]
fn add_json_episodio_con_number_null() {
    let fx = Fixture::new(MINI_YAML, "demo", "Show de prueba");
    let out = common::run_ok(&fx, &["add", "Nuevo episodio", "--json"]);
    let doc = parse(&out);

    assert_eq!(doc["action"], Value::from("add"));
    assert!(
        doc["episode"]["number"].is_null(),
        "number debe ser null: {}",
        doc["episode"]
    );
    assert_eq!(doc["episode"]["title"], Value::from("Nuevo episodio"));
    assert_eq!(doc["episode"]["status"], Value::from("scripted"));
    assert!(
        doc["episode"]["slug"].is_string(),
        "slug derivado: {}",
        doc["episode"]
    );
}

/// `add --json`: forma `add <num> "<título>"` ya no se acepta como número;
/// los posicionales se unen como título y el episodio queda sin número (D2).
#[test]
fn add_json_posicional_numerico_no_es_numero() {
    let fx = Fixture::new(MINI_YAML, "demo", "Show de prueba");
    let out = common::run_ok(&fx, &["add", "103", "Cuarto", "--json"]);
    let doc = parse(&out);
    assert_eq!(doc["action"], Value::from("add"));
    assert!(
        doc["episode"]["number"].is_null(),
        "número no debe interpretarse: {}",
        doc["episode"]
    );
    assert_eq!(doc["episode"]["title"], Value::from("103 Cuarto"));
}

/// `insert --json`: objetivo por `slug`, no desplaza números
#[test]
fn insert_json_por_slug_desplaza_solo_fechas() {
    const INSERT_YAML: &str = "\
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
    slug: urgente
    season: 9
    date: 2026-10-29
    title: \"Urgente\"
    status: scripted
  - number: null
    slug: siguiente
    season: 9
    date: 2026-11-02
    title: \"Siguiente\"
    status: scripted
";
    let fx = Fixture::new(INSERT_YAML, "demo", "Show de prueba");
    let out = common::run_ok(
        &fx,
        &[
            "insert", "--before", "urgente", "--title", "Nuevo", "--json",
        ],
    );
    let doc = parse(&out);

    assert_eq!(doc["action"], Value::from("insert"));
    // El nuevo episodio tiene number: null
    assert!(
        doc["episode"]["number"].is_null(),
        "nuevo sin número: {}",
        doc["episode"]
    );
    // No hay shifts de números (solo fechas, pero el JSON actual tiene "shifts" para números)
    // En la nueva espec, shifts puede estar vacío o no existir para números
    // Verificamos que el episodio publicado 100 sigue intacto
    let reloaded = podtrack::tracker::load_tracker(&fx.tracker).expect("reload");
    let pub_ep = common::by_slug(&reloaded, "publicado");
    assert_eq!(pub_ep.number, Some(100), "publicado conserva número");
}

/// `unnumber --json`: ya cubierto en tests/unnumber.rs, pero verificamos el documento aquí también
#[test]
fn unnumber_json_documento_completo() {
    let fx = Fixture::new(common::B4_YAML, "demo", "Show de prueba");
    let out = common::run_ok(&fx, &["unnumber", "--json"]);
    let doc = parse(&out);

    assert_eq!(doc["schema_version"], Value::from(1));
    assert_eq!(doc["show"], Value::from("demo"));
    assert_eq!(doc["action"], Value::from("unnumber"));
    assert_eq!(doc["dry_run"], Value::from(false));

    let changes = doc["changes"].as_array().expect("changes array");
    assert_eq!(changes.len(), 2, "dos episodios afectados: {changes:?}");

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
        assert!(change["number"].is_null(), "number null: {change}");
        assert!(change["slug"].is_string(), "slug: {change}");
        // Solo no publicados (en B4_YAML, ambos provisionales son `scripted`)
        assert_eq!(
            change["status"],
            Value::from("scripted"),
            "status: {change}"
        );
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
