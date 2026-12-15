# unnumber Specification

## Purpose
Definir el subcomando de cirugía `unnumber`, que retira el `number` a todos los episodios no publicados de la parrilla, cerrando la era del número provisional y dejando a los publicados con su número congelado intacto.

## Requirements

### Requirement: `unnumber` anula el número de los no publicados

`podtrack unnumber` SHALL anular el `number` (dejarlo `null`) de **todos** los episodios cuyo `status` NO sea `published`. Los episodios publicados SHALL permanecer **exactamente** inalterados en su número (y demás campos). Cuando no haya ningún episodio no publicado con número, `unnumber` SHALL NO escribir y SHALL informar de que no había nada que anular.

#### Scenario: anula los no publicados y respeta los publicados
- **GIVEN** un tracker con publicados `#866`–`#868` y no publicados con provisionales `#869`–`#871`
- **WHEN** se invoca `podtrack unnumber`
- **THEN** los no publicados SHALL quedar con `number: null`
- **AND** los publicados SHALL conservar sus números `#866`, `#867` y `#868`
- **AND** el estado y la fecha de cada episodio SHALL permanecer inalterados

#### Scenario: sin provisionales no escribe
- **GIVEN** un tracker en el que ningún no publicado tiene número
- **WHEN** se invoca `podtrack unnumber`
- **THEN** SHALL salir con código `0`
- **AND** NO SHALL escribir el tracker ni crear ningún `.bak`

### Requirement: `unnumber` es idempotente

`unnumber` SHALL poder ejecutarse repetidamente con el mismo resultado: una segunda pasada sobre un tracker ya limpiado NO SHALL cambiar nada ni SHALL considerar el estado un error.

#### Scenario: segunda pasada sin cambios
- **GIVEN** un tracker tras un primer `unnumber`
- **WHEN** se invoca `podtrack unnumber` de nuevo
- **THEN** el tracker SHALL quedar idéntico
- **AND** NO SHALL crearse ningún `.bak`

### Requirement: `unnumber --dry-run` previsualiza sin escribir

Con `--dry-run`, `unnumber` SHALL imprimir la previsualización de los episodios que anularía y NO SHALL escribir el tracker ni crear `.bak`.

#### Scenario: dry-run no toca el tracker
- **GIVEN** un tracker con no publicados numerados
- **WHEN** se invoca `podtrack unnumber --dry-run`
- **THEN** el contenido del tracker SHALL permanecer inalterado
- **AND** NO SHALL crearse ningún `.bak`

### Requirement: `unnumber` informa por episodio

`unnumber` SHALL informar, para cada episodio afectado, el número que se le retira y su identificación (`slug`), y SHALL cerrar con un resumen del total de episodios afectados.

#### Scenario: informe y resumen
- **GIVEN** un tracker con tres no publicados numerados
- **WHEN** se invoca `podtrack unnumber`
- **THEN** SHALL listarse los tres episodios con su número retirado y su `slug`
- **AND** SHALL imprimirse un resumen con el total `3`

### Requirement: `unnumber` escribe de forma atómica y con backup

Toda escritura de `unnumber` SHALL copiar el tracker previo a `<tracker>.yaml.bak` y SHALL ser atómica (temporal + rename).

#### Scenario: se conserva el estado anterior
- **GIVEN** un tracker con no publicados numerados
- **WHEN** se invoca `podtrack unnumber` sin `--dry-run`
- **THEN** SHALL existir `<tracker>.yaml.bak` con el contenido previo
