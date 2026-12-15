# parity-golden-divergence Specification

## Purpose
Definir el contrato del **registro de divergencias** frente al golden congelado: cuando una decisión de producto cambia deliberadamente la salida de un comando ya cubierto por el golden, el caso superado SHALL declararse de forma nombrada y justificada y excluirse del test de paridad, SIN reescribir el golden.

## Requirements

### Requirement: El golden congelado no se reescribe

`tests/golden/**` SHALL ser **solo lectura**: ningún test ni proceso SHALL modificar, regenerar ni borrar sus ficheros. La paridad con el oráculo retirado SHALL ser evidencia histórica, no un contrato vivo: una decisión de producto puede separar al binario del oráculo sin invalidar el golden.

#### Scenario: un test que regenerase el golden falla
- **GIVEN** la suite completa
- **WHEN** se ejecuta
- **THEN** `git status --porcelain tests/golden/` SHALL quedar vacío
- **AND** ningún test SHALL escribir bajo `tests/golden/`

### Requirement: La divergencia se declara por caso, nombrada y justificada

Cuando un comando cubierto por el golden cambie por decisión, el test de paridad correspondiente SHALL excluir **exactamente** los casos afectados, nombrándolos por su etiqueta (el `argv` unido por espacios) y acompañándolos de una **justificación** legible (comentario junto a la lista de exclusión o manifiesto de divergencia). La exclusión SHALL ser específica por caso y por fixture; NO SHALL desactivar la paridad entera de un comando si solo divergen algunos casos.

#### Scenario: se excluye el caso concreto, no el comando entero
- **GIVEN** un comando en paridad cuyo caso `X` diverge por decisión y cuyo caso `Y` sigue en paridad
- **WHEN** se ejecuta el test de paridad de ese comando
- **THEN** el caso `X` SHALL excluirse nombrado y justificado
- **AND** el caso `Y` SHALL seguir comparándose contra el golden

#### Scenario: la divergencia es legible
- **GIVEN** una exclusión en un test de paridad
- **WHEN** se lee el test
- **THEN** la exclusión SHALL estar acompañada de un comentario o entrada de manifiesto que explique el motivo y referencia el change que la introdujo
