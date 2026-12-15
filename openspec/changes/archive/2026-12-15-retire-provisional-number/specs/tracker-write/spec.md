# Spec Delta

## ADDED Requirements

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

## REMOVED Requirements

### Requirement: `add` da de alta un episodio `scripted` con número opcional

**Reason**: el número provisional de los episodios no publicados se retira (un no publicado SHALL tener `number: null`); la forma `add <num> "<título>"` y la asignación del hueco provisional dejan de existir.
**Migration**: usar `add "<título>"` (sin número). Los no publicados con número provisional se limpian con `unnumber`.

### Requirement: `insert` desplaza números, fechas y material

**Reason**: `insert` deja de desplazar números (los publicados están congelados y los no publicados no tienen) y pasa a apuntar por `slug`, desplazando solo fechas.
**Migration**: usar `insert --before <slug> --title "<título>"`.