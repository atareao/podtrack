# Spec Delta

## MODIFIED Requirements

### Requirement: El episodio es una entidad tipada

Un episodio SHALL modelarse con los campos `number` (entero opcional), `slug` (opcional), `season`, `date`, `title` y `status`. `status` SHALL ser uno de `pending`, `scripted`, `recorded` o `published` —los mismos cuatro del esquema canónico del perfil (`shows/README.md`) y de la implementación de referencia—. Un `status` fuera de ese conjunto SHALL ser un error de lectura, no un valor tolerado.

Un episodio **no publicado** (`pending`, `scripted` o `recorded`) SHALL tener su `number` ausente (`null`). Solo un episodio `published` SHALL tener número, y ese número SHALL ser `max(number de los publicados) + 1` en el momento de publicarse. Ninguna otra operación SHALL asignar número a un episodio no publicado.

#### Scenario: un estado desconocido no se acepta
- **GIVEN** una entrada del tracker con `status: cancelled`
- **WHEN** se lee el tracker
- **THEN** SHALL fallar indicando que el estado no es válido

#### Scenario: `number` puede faltar
- **GIVEN** una entrada con `number: null`
- **WHEN** se lee el tracker
- **THEN** el episodio SHALL cargarse con su número ausente
- **AND** NO SHALL ser un error

#### Scenario: un no publicado no tiene número
- **GIVEN** una entrada no publicada (`scripted`) con `number: null`
- **WHEN** se lee el tracker
- **THEN** el episodio SHALL cargarse con su número ausente
- **AND** ninguna superficie SHALL presentarlo con número

### Requirement: La parrilla se ordena por fecha, no por número

La colección de episodios SHALL ordenarse por `date` ascendente. Cuando dos episodios comparten fecha, el desempate SHALL ser la **posición del episodio en la lista del tracker** (orden estable de la lectura), NO su `number`. Los episodios sin fecha (`TBD` o vacía) SHALL colocarse al final del orden.

#### Scenario: el número no ordena
- **GIVEN** un episodio con `date: 2026-10-26` y `number: 900` (publicado) y otro con `date: 2026-10-29` y `number: 843` (publicado)
- **WHEN** se listan ordenados
- **THEN** el de `2026-10-26` SHALL aparecer primero, pese a tener número mayor

#### Scenario: sin fecha va al final
- **GIVEN** un episodio con `date: TBD`
- **WHEN** se listan ordenados
- **THEN** SHALL aparecer después de todos los que sí tienen fecha

#### Scenario: el desempate es la posición de lista, no el número
- **GIVEN** dos episodios no publicados con la misma `date: 2026-10-29`, ambos sin número, y el que ocupa la posición anterior en la lista se añadió antes
- **WHEN** se listan ordenados
- **THEN** SHALL aparecer primero el que ocupa la posición anterior en la lista del tracker