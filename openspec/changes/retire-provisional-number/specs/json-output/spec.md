# Spec Delta

## MODIFIED Requirements

### Requirement: El documento identifica el show y su carga útil

Todo documento `--json` SHALL incluir la clave `show` con el slug del show resuelto y una carga útil propia del comando. Para `status`, la carga útil SHALL incluir el siguiente a publicar con su `number` (**que SHALL ser `null` para un no publicado**), `slug`, `date` y la ruta de su material. Para `get`, la carga útil SHALL incluir `episode` con `number`, `slug`, `season`, `date`, `title`, `status` y `material` (la ruta del material del episodio, calculada con la **regla única** de resolución de material, `<raíz de material>/<dir>`, que SHALL ser absoluta cuando el `tracker:` del perfil lo sea; o `null` si el episodio no tiene `slug`). Para `neighborhood`, la carga útil SHALL incluir `episode` (el episodio de referencia) y las listas `before` y `after` (los vecinos anteriores y siguientes), con los campos `number`, `slug`, `season`, `date`, `title` y `status` en cada episodio y **sin** ruta de material. Ambas listas SHALL ir en orden ascendente de `number`, de modo que el **último** elemento de `before` es el vecino inmediatamente inferior y el **primero** de `after` el inmediatamente superior. Las dos claves SHALL estar siempre presentes, aunque la lista esté vacía.

#### Scenario: `status --json` expone el siguiente a publicar
- **GIVEN** un tracker con un no publicado sin número
- **WHEN** se invoca `podtrack status --json`
- **THEN** `next_to_publish.number` SHALL ser `null`
- **AND** `next_to_publish` SHALL incluir `slug` y su `material`

#### Scenario: `get --json` fija el material del episodio
- **GIVEN** un perfil con `episodes.scripts.dir: "{slug}"` y un episodio con `slug: primer-episodio`
- **WHEN** se invoca `podtrack get primer-episodio --json`
- **THEN** `episode.material` SHALL ser la ruta `<raíz de material>/primer-episodio`

#### Scenario: `get --json` sin slug deja `material` a `null`
- **GIVEN** un episodio sin `slug`
- **WHEN** se invoca `podtrack get <número> --json`
- **THEN** `episode.material` SHALL ser `null`

#### Scenario: `get --json` con plantilla numérica
- **GIVEN** un perfil con `episodes.scripts.dir: "episodio-{n:02d}"` y un episodio de número `7`
- **WHEN** se invoca `podtrack get <episodio> --json`
- **THEN** `episode.material` SHALL ser la ruta `<raíz de material>/episodio-07`

#### Scenario: `neighborhood --json` parte la vecindad en anteriores y siguientes
- **GIVEN** un tracker con episodios de números `676`, `677`, `678`, `679` y `680`
- **WHEN** se invoca `podtrack neighborhood 678 --json`
- **THEN** `episode.number` SHALL ser `678`
- **AND** `before` SHALL contener los números `676` y `677`, con `677` en último lugar
- **AND** `after` SHALL contener los números `679` y `680`, con `679` en primer lugar
- **AND** `schema_version` SHALL seguir siendo `1`
- **AND** ningún episodio SHALL incluir la clave `material`

#### Scenario: `neighborhood --json` sin vecinos deja listas vacías
- **GIVEN** un tracker con un solo episodio numerado
- **WHEN** se invoca `podtrack neighborhood <ese número> --json`
- **THEN** `before` y `after` SHALL ser listas vacías
- **AND** ninguna de las dos claves SHALL omitirse del documento

### Requirement: Los comandos de cirugía emiten un documento `--json`

Con `--json`, cada comando de cirugía SHALL emitir en `stdout` un único documento JSON con `schema_version`, `show`, `action`, `changes` (lista de las entidades afectadas) y `dry_run`. Los avisos que en texto irían a `stderr` SHALL representarse dentro del documento y NO SHALL romper el contrato de un único JSON en `stdout`.

#### Scenario: `renumber --json` lista los episodios renumerados
- **GIVEN** una invocación `renumber --from 843 --delta 1 --json`
- **WHEN** el comando se ejecuta con éxito
- **THEN** `stdout` SHALL ser un único JSON válido
- **AND** SHALL incluir `action` de renumeración y en `changes` los pares `#old → #new`

#### Scenario: `backfill-slugs --json` lista los slugs asignados
- **GIVEN** una invocación `backfill-slugs --json`
- **WHEN** el comando se ejecuta con éxito
- **THEN** el JSON SHALL incluir en `changes` los episodios con su `slug` asignado

#### Scenario: `migrate-material --json` refleja las colisiones
- **GIVEN** una invocación `migrate-material --json` con una carpeta en colisión
- **WHEN** el comando termina
- **THEN** el JSON SHALL representar la colisión en su carga útil
- **AND** el código de salida SHALL seguir siendo `1`

#### Scenario: `unnumber --json` lista los episodios afectados
- **GIVEN** un tracker con episodios no publicados con número provisional
- **WHEN** se invoca `unnumber --json`
- **THEN** `stdout` SHALL ser un único JSON válido
- **AND** SHALL incluir `action: "unnumber"` y en `changes` los episodios que pasan a `number: null`
- **AND** NO SHALL listar ningún episodio publicado

#### Scenario: `--dry-run --json` marca la previsualización
- **GIVEN** una invocación `--dry-run --json`
- **WHEN** el comando se ejecuta
- **THEN** el documento SHALL incluir `dry_run: true`
- **AND** NO SHALL escribirse el tracker ni el material

#### Scenario: sin `--json`, la salida de texto no cambia
- **GIVEN** una invocación sin `--json` de un comando de cirugía
- **WHEN** el comando se ejecuta con éxito
- **THEN** `stdout` SHALL contener la salida de texto byte a byte, sin JSON