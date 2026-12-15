# tracker-write Specification

## Purpose
Definir la superficie de **escritura** de la parrilla —`add`, `update`, `publish`, `insert` y `move`— con el mismo contrato que la implementación de referencia: misma salida de texto, mismos *exit codes* y el mismo tracker resultante. Es la mitad que muta los datos, y donde vive la semántica del número provisional frente al autoritativo.

## Requirements

### Requirement: Toda escritura usa el escritor canónico y confirma en stdout

Cada comando que muta el tracker SHALL persistir mediante el escritor canónico (`save_tracker`: cabecera, orden de campos, backup `.bak` y escritura atómica) y SHALL imprimir su confirmación de guardado. Ningún comando SHALL escribir el fichero por otra vía.

#### Scenario: se crea el backup y el tracker queda reordenado
- **GIVEN** un tracker existente al que se le añade un episodio
- **WHEN** el comando termina con éxito
- **THEN** SHALL existir `<tracker>.yaml.bak` con el contenido previo
- **AND** el tracker SHALL quedar reescrito en el formato canónico y ordenado por fecha

### Requirement: `update` cambia el estado de un episodio

`update` SHALL resolver el episodio por número o por `slug` y SHALL cambiar su `status` y/o su `title`, según los flags `--status` y `--title`. SHALL exigir **al menos uno** de los dos: una invocación sin ninguno SHALL ser un error de uso. Un estado inválido, un **título vacío** o un objetivo inexistente SHALL ser un error con código distinto de cero, sin escribir. Al retitular, el `slug` NO SHALL cambiar: es la identidad estable y la ruta del material no se altera.

#### Scenario: cambio de estado
- **GIVEN** un episodio `scripted`
- **WHEN** se invoca `update <slug> --status recorded`
- **THEN** su `status` SHALL pasar a `recorded` y SHALL persistirse

#### Scenario: objetivo inexistente no escribe
- **GIVEN** un identificador que no corresponde a ningún episodio
- **WHEN** se invoca `update no-existe --status recorded`
- **THEN** SHALL salir con un código distinto de cero
- **AND** el tracker SHALL permanecer inalterado

#### Scenario: cambio de título conserva el slug
- **GIVEN** un episodio con `slug: la-memoria-de-valet`
- **WHEN** se invoca `update <slug> --title "¿Cómo se le da memoria a una IA?"`
- **THEN** su `title` SHALL cambiar al nuevo
- **AND** su `slug` SHALL seguir siendo `la-memoria-de-valet`

#### Scenario: estado y título a la vez
- **GIVEN** un episodio `scripted`
- **WHEN** se invoca `update <slug> --status recorded --title "Otro título"`
- **THEN** SHALL cambiar tanto el `status` como el `title`

#### Scenario: sin `--status` ni `--title` es error de uso
- **GIVEN** un episodio existente
- **WHEN** se invoca `update <slug>` sin ningún flag
- **THEN** SHALL salir con un código distinto de cero
- **AND** NO SHALL modificar el tracker

#### Scenario: título vacío no escribe
- **GIVEN** un episodio existente
- **WHEN** se invoca `update <slug> --title "   "`
- **THEN** SHALL salir con un código distinto de cero
- **AND** el tracker SHALL permanecer inalterado

### Requirement: `publish` estampa el número público autoritativo

`publish` SHALL fijar el `number` del episodio como `max(number de los publicados) + 1` (o `1` si no hay ninguno) y su `status` como `published`. El número **NO SHALL reutilizarse**. Si el episodio traía un provisional distinto, SHALL informarlo. Si **otro** episodio no publicado ocupaba ya ese número, SHALL anularle el número (`number: null`). Un episodio ya publicado SHALL ser un error.

#### Scenario: se estampa `max(publicados)+1`
- **GIVEN** un último publicado `#842` y un no publicado con provisional `#869`
- **WHEN** se invoca `publish <slug>`
- **THEN** el episodio SHALL quedar `published` con `number: 843`
- **AND** SHALL informarse del cambio `provisional #869 → #843`

#### Scenario: no se reutiliza un número ya publicado
- **GIVEN** un episodio ya publicado con `#843`
- **WHEN** se publica otro
- **THEN** el nuevo SHALL recibir `#844`, nunca `#843`

### Requirement: `move` cambia la fecha de emisión a un día publicable

`move <num|slug> --date <YYYY-MM-DD>` SHALL cambiar la fecha del episodio. La fecha SHALL ser un día de publicación (lunes o jueves); otra fecha SHALL ser un error. Una fecha ya ocupada por otro episodio SHALL ser un error de colisión, sin escribir.

#### Scenario: fecha no publicable falla
- **GIVEN** que los días de publicación son lunes y jueves
- **WHEN** se invoca `move <slug> --date 2026-10-28` (miércoles)
- **THEN** SHALL salir con un código distinto de cero
- **AND** el tracker SHALL permanecer inalterado

### Requirement: `--dry-run` no escribe nada

`publish`, `insert` y `move` SHALL aceptar `--dry-run`. Con él, SHALL imprimir la previsualización de los cambios y NO SHALL escribir ni el tracker ni renombrar material alguno.

#### Scenario: dry-run no toca el tracker ni el disco
- **GIVEN** un tracker y un árbol de material con estado conocido
- **WHEN** se invoca cualquiera de los comandos con `--dry-run`
- **THEN** el contenido del tracker SHALL permanecer inalterado
- **AND** el árbol de material SHALL permanecer inalterado
- **AND** NO SHALL crearse ningún `.bak`

### Requirement: Los errores van a `stderr` y el código de salida es contrato

En caso de error, el comando SHALL escribir el mensaje en `stderr` y SHALL salir con un código distinto de cero, reproduciendo los códigos de la implementación de referencia. En caso de éxito, SHALL salir con `0`.

#### Scenario: tracker ausente
- **GIVEN** una ruta de tracker que no existe
- **WHEN** se invoca cualquier comando de escritura
- **THEN** SHALL escribir el error en `stderr` y SHALL salir con un código distinto de cero

### Requirement: `add` da de alta un episodio `scripted` sin número

`add` SHALL aceptar el título y SHALL NO aceptar ni asignar número alguno: la forma `add <num> "<título>"` NO SHALL existir y un posicional numérico NO SHALL interpretarse como número. El episodio nuevo SHALL quedar con `number: null` y `status: scripted`. SHALL derivar el `slug` del título (sufijándolo `-2`, `-3`, … si colisiona con un `slug` ya presente) salvo que se pase `--slug`, en cuyo caso SHALL usarse tal cual; si el título no produce un `slug` utilizable y no se pasa `--slug`, el episodio SHALL quedar sin `slug`. La fecha por defecto SHALL ser la siguiente publicable y la temporada, la actual.

#### Scenario: se da de alta sin número
- **GIVEN** un tracker con publicados hasta `#868`
- **WHEN** se invoca `add "Nuevo episodio"`
- **THEN** el episodio SHALL crearse con `number: null`, `status: scripted` y un `slug` derivado del título
- **AND** NO SHALL asignarse ningún número provisional

#### Scenario: un posicional numérico no es el número
- **GIVEN** un tracker cualquiera
- **WHEN** se invoca `add 103 "Cuarto"`
- **THEN** el número SHALL NO interpretarse como tal
- **AND** el episodio SHALL quedar con `number: null`

#### Scenario: el slug se deriva del título
- **GIVEN** un tracker sin ningún `slug` que colisione
- **WHEN** se invoca `add "Cómo montar un NAS"`
- **THEN** el episodio SHALL quedar con `slug: como-montar-un-nas`

### Requirement: `insert` inserta por slug y desplaza solo fechas

`insert --before <slug> --title "<título>"` SHALL colocar el episodio nuevo en la fecha del episodio identificado por `<slug>` y SHALL avanzar un *slot* de fecha (`next_slot`) a todos los episodios con fecha posterior. `insert` NO SHALL modificar ningún `number`: los números de los publicados están congelados y los no publicados no tienen. Un `<slug>` inexistente SHALL ser un error. Insertar antes de un episodio **publicado** SHALL ser un error. Una fecha aportada que no coincida con el slot SHALL ser un error. `insert` NO SHALL renombrar material **nunca** (ni en layouts numéricos ni en layouts basados en `{slug}`); la migración de layout sigue siendo responsabilidad de `migrate-material`/`rename-material`.

El episodio nuevo SHALL derivar su `slug` del título (`slugify` a kebab-case), sufijándolo `-2`, `-3`, … si colisiona con un `slug` ya presente, salvo que se aporte `--slug`, en cuyo caso SHALL usarse tal cual. Si el título no produce un `slug` utilizable y no se aporta `--slug`, SHALL quedar sin `slug`.

#### Scenario: desplaza solo fechas, sin tocar números
- **GIVEN** un tracker con un no publicado `slug: urgente` en `2026-10-29` y otro no publicado `slug: siguiente` en `2026-11-02`
- **WHEN** se invoca `insert --before urgente --title "Nuevo"`
- **THEN** el episodio nuevo SHALL quedar en `2026-10-29` con `number: null`
- **AND** `urgente` SHALL pasar a `2026-11-02` y `siguiente` al slot siguiente
- **AND** ningún `number` SHALL cambiar

#### Scenario: no renombra material nunca
- **GIVEN** un perfil con material existente (tanto si su `dir` usa `{slug}` como si usa token numérico)
- **WHEN** se invoca `insert --before <slug> --title "Nuevo"`
- **THEN** ninguna carpeta ni fichero de material SHALL cambiar de nombre

#### Scenario: insertar antes de un publicado falla
- **GIVEN** un episodio publicado `#843`
- **WHEN** se invoca `insert --before <slug de un publicado> --title "Nuevo"`
- **THEN** SHALL salir con un código distinto de cero
- **AND** el tracker SHALL permanecer inalterado

#### Scenario: un slug inexistente falla
- **GIVEN** un `slug` que no corresponde a ningún episodio
- **WHEN** se invoca `insert --before no-existe --title "Nuevo"`
- **THEN** SHALL salir con un código distinto de cero

#### Scenario: el slug derivado se sufija si colisiona
- **GIVEN** un tracker que ya tiene un episodio con `slug: urgente`
- **WHEN** se invoca `insert --before <slug> --title "Urgente"`
- **THEN** el episodio nuevo SHALL quedar con `slug: urgente-2`
