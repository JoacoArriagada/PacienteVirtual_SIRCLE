# Datos, invariantes y recuperación · M02

SQLite local en `sircle-datos` es autoritativa. Las entidades con mayúscula son conceptos de dominio. Los nombres físicos existentes corresponden a `backend/migrations/` y se conservan. La revisión clínica, la revisión de escritura del intento y la revisión de la devolución son independientes.

```mermaid
erDiagram
    IDENTIDAD ||--o{ SESION : acredita
    IDENTIDAD ||--o{ ASIGNACION : participa
    ASIGNACION ||--o{ INTENTO : delimita
    VERSION_CLINICA ||--o{ INTENTO : fija
    VERSION_CLINICA ||--o{ HECHO : autoriza
    REVISION_FUENTE ||--o{ HECHO : sustenta
    CATALOGO ||--o{ INTENCION : define
    CATALOGO ||--o{ INTENTO : gobierna
    INTENCION }o--o{ HECHO : habilita
    INTENTO ||--o{ RESERVA : protege
    INTENTO ||--o{ TURNO : ordena
    TURNO ||--o{ REFERENCIA : cita
    INTENTO ||--o{ ENCUESTA : separa
    INTENTO ||--o| ENTREGA : congela
    ENTREGA ||--|| TRABAJO : origina
    TRABAJO ||--o| EVALUACION : produce
    EVALUACION ||--|{ REVISION : conserva
    REVISION ||--o| PUBLICACION : expone
```

## Datos conservados y ampliaciones

| Entidad y ubicación | Identidad, vínculos y reglas |
|---|---|
| Identidad, Sesión y Asignación · `identidades`, `sesiones`, `asignaciones` | Rol estudiante o docente. `Sesion.huella` es SHA-256 del token de la cookie, única. `Sesion.vence` es época en segundos, duración actual 8 h. Autenticar de nuevo en cada frontera. La asignación une actividad, estudiante y docente. Caducar sesión no borra intento. |
| Intento · `intentos` | ID interno, estudiante, actividad, escenario, versión clínica, instrumento, forma y rúbrica fijada con versión y SHA-256. `Intento.revision` entero ≥0 creciente. `pre_pendiente → atencion → entregado`. Fase clínica independiente, inicialmente `inicial`. Pre y post pendientes, respondidos u omitidos, con cierre irreversible en el momento correspondiente. Respetar unicidad de actividad/estudiante de M01. |
| Operación · `operaciones` | PK (identidad_id, ambito, clave). Ámbito de alta = actividad, escrituras clínicas = intento. Conservar los ámbitos docentes existentes. `Operacion.clave` no vacía de 1–128 bytes. `Operacion.huella` SHA-256 hexadecimal de acción, LF y JSON tipado estable de M01. `Operacion.respuesta` JSON definitivo, necesario también para detectar acuses sin evento. ID público opaco estable por operación, vinculado al ámbito y propietario desde la reserva hasta el acuse. Resolver desde reservas, ejecuciones y operaciones propias según [API](contracts/api.md#conciliación-sin-clave). Reusar `Operacion::id` solo si es inequívoco y no revela la clave. Verificar unicidad al resolver, sin deducir por texto, tiempo o última revisión. |
| Reserva · `reservas_operaciones` | Misma PK y huella, FK de ámbito al intento. `Reserva.toma_id` aleatoria única por adquisición, `Reserva.vence` en segundos UTC, cero para inactiva. Duración 30 s, renovar cada 10 s desde reserva hasta resolución, solo si sigue vigente. Una fila activa por intento. Conservar huella de fallidos. |
| Ejecución · nueva `ejecuciones` | `Ejecucion.id` aleatoria única, enlaza operación y toma, intento, revisión de partida, agente, secuencia de llegada, generación de canal y motor, clase, instante original, límite, ruta, motivo y fin. FK a intento y, para Evaluador, entrega. Estados y barrera debajo. Identificadores lógicos distintos de los secretos de permiso. Sin prompts, token de sesión ni credenciales. |
| Hecho · `hechos`, `versiones_fuentes`, `revisiones_fuente` | Clave (versión clínica, fase, hablante, id), condición, respuesta aprobada, fuente, revisión, línea y pasaje verificables. Conservar los 14 originales y sus huellas. Un registro dinámico requiere origen del propio intento y permiso de voz. |
| Catálogo · nuevas `catalogos`, `intenciones`, `catalogo_intento` | `Catalogo.version` inmutable y huella del conjunto de reglas, léxico, instrucciones, versiones compatibles y ejemplos revisados. `Intencion.id` canónico único dentro de la versión, con variantes, exclusiones, visibilidad y vínculos tipados a hechos autorizados por versión, fase y voz. PK de asociación por intento, con FK a versión de catálogo. Fijarla al abrir. Históricos usan manifiesto legado. |
| Turno y Referencia · `turnos`, nueva `referencias_turno` | Operación única, (intento, orden) único creciente desde 1. Pregunta, respuesta, agente, voz efectiva, fase, tipo, revisión y traza privada. Por turno y posición de cita, intención, polaridad, instante clínico documentado, hecho o evento con origen, y turno antecedente opcional del mismo intento, anterior al actual. Aclaración y ausencia no crean hallazgos. |
| Evidencia e instrumento | Conservar mediciones, registro en ficha, exploraciones, orden de ECG y su consulta, apuntes, hipótesis y vínculos a registros propios. Las formas y decisiones de encuesta se conservan fuera de las evidencias de calificación. |
| Entrega · `entregas` | Una por intento, incluso parcial. Revisión de corte, instante, caso, rúbrica y SHA-256, instantánea inmutable de borrador, evidencias, turnos, exploraciones, órdenes y anomalías de acuse. No incorporar encuestas ni cambios posteriores. |
| Trabajo · `trabajos_evaluacion` | PK/FK entrega_id, fecha de creación, estado físico `pendiente/en_curso/terminado`, toma, vencimiento, reintentar_desde y último error. Añadir `Trabajo.intentos` entero ≥0 por ciclo, `Trabajo.manual` booleano, `Trabajo.llegada_ms` UTC original y `Trabajo.secuencia` única creciente para desempate. Manual implica pendiente sin toma, excluido del automático. Registrar el ciclo por la entrega inicial o el acuse de reactivación, su inicio y el motivo de demora sin alterar llegada ni secuencia. Persistir y reconciliar los [límites de espera](contracts/planificacion.md#plazo-y-recuperación-del-mismo-trabajo) tras reinicio. Conservar historial de ciclos y motivos en ejecución/traza. |
| Evaluación, revisión, publicación | Una evaluación por entrega y operación, borrador y traza restringida, revisión inicial y versiones sucesivas con motivo, autor, citas y ponderaciones congeladas. Solo la revisión elegida por docente asignado puede ser visible al titular tras cerrar post. Conservar rectificaciones previas. |

El registro revisado de ejemplos acompaña al catálogo privado versionado con fuente, familia, diagnóstico, inclusión o descarte, motivo y resultados. SQLite conserva la asociación y el material activo verificable. Las pruebas inéditas viven separadas del material que carga el servidor. Activar o revertir cambia solo la selección para intentos nuevos. Mantener intérpretes y artefactos compatibles para reproducir versiones anteriores. Evitar sobrescribir datos con igual versión y distinta huella.

## Límites transaccionales

1. **Recepción.** Autenticar y resolver propietario y asignación. Dentro de IMMEDIATE breve, resolver acuse, conflicto o reserva existente antes de comprobar las precondiciones de una acción nueva. Comprobar revisión esperada y exclusión. Reservar el turno y registrar su llegada y revisión en la misma transacción. Las escrituras deterministas cortas distintas del turno se serializan y confirman en su transacción sin reserva externa. No esperar cola, HTTP, IPC, temporizador o permiso dentro de SQLite.
2. **Competencia.** Una reserva viva excluye otra escritura clínica del intento con 409 antes del cálculo. Una entrega válida puede cerrar la atención según M01. En el mismo commit marca el turno pendiente como invalidado, deja sin autoridad su toma y congela solo lo ya confirmado. Nunca publica el turno tardío. Si el turno confirmó primero, la revisión de entrega es obsoleta. El permiso físico sigue ocupado hasta fin comprobado. La primera consulta de ECG que marca `consultado_en` también es escritura. Serializar y hacer idempotente por orden, conservando el GET heredado. Para el ECG usar en el ámbito del propietario e intento una clave interna estable reservada a la acción y orden, sin colisión con claves de cliente, y la huella de acción y orden canónicas. Revalidar revisión bajo exclusión según el contrato HTTP. Una primera lectura competidora incompatible obtiene 409. Guardar marca, revisión y acuse juntos. Relecturas autorizadas recuperan el resultado sin otra escritura. Respetar marcas legadas.
3. **Despacho.** Registrar autorización exclusiva antes de cualquier posible envío. Revalidar sesión o mandato durable de entrega, titular, asignación, versión, estado, revisión y toma. Leer proyecciones bajo una instantánea breve. Cerrar antes del cómputo y verificar otra vez la vigencia antes de enviar. Si cambia algo cancelar sin emitir la llamada.
4. **Resolución.** En IMMEDIATE, comprobar de nuevo las condiciones, incluida la toma vigente. Actualización condicional por revisión y estado con exactamente una fila, guardar resultado, referencias, traza y acuse, consumir reserva y marcar desenlace, todo o nada. Un fallo conserva el estado previo, sin falso éxito. Resultado obsoleto deja solo incidencia privada. Recuperar acuse tras respuesta perdida sin recalcular.
5. **Entrega y evaluación.** Conservar la unidad de commit de `entregas::confirmar`. Notificar después. Bajo el permiso exclusivo del planificador, vincular el ID de ejecución reservado a la toma nueva por comparación condicional de estado, ciclo y elegibilidad antes del contexto. Congelar versión y huella para validar el borrador fuera de la transacción de escritura. En el commit final comprobar de nuevo la entrega inmutable, la toma y la unicidad. Guardar evaluación, revisión 1, traza y finalización juntas. Un post posterior a la entrega no invalida el mandato.

## Ejecuciones y recuperación

```mermaid
stateDiagram-v2
    [*] --> Reservada
    Reservada --> Confirmada : determinista válida
    Reservada --> Pendiente : admitida
    Reservada --> Resuelta : rechazo
    Pendiente --> Autorizada : planificador
    Pendiente --> Resuelta : cancelada o vencida
    Autorizada --> Resuelta : sin envío probado
    Autorizada --> Enviando : barrera durable
    Enviando --> Incierta : pierde confirmación de fin
    Enviando --> Finalizada : fin verificable
    Incierta --> Finalizada : fin tardío o generación anterior detenida
    Finalizada --> Confirmada : toma y revisión válidas
    Finalizada --> Resuelta : descarte o incidencia
    Confirmada --> [*]
    Resuelta --> [*]
```

Separar estado físico del envío y derecho a confirmar. Invalidar, caducar o desconectar al usuario puede resolver su espera sin remover la barrera. Persistir el motivo y la marca de invalidación. Una sola ejecución en Autorizada, Enviando o Incierta entre las dos clases. La entrega pendiente y el trabajo lógico sobreviven a los ciclos de ejecución. En evaluación, asociar cada toma nueva con una ejecución diferente y con la misma entrega. La reserva por intento de entrevista no bloquea el post de la entrega. Tras caída, reconciliar primero los acuses y las barreras según el [contrato de planificación](contracts/planificacion.md). Los pendientes de entrevista sin cuerpo recuperable pasan a conciliación de solo lectura. Un reintento requiere acción expresa, clave original, huella y revisión válidas. Conservar primera llegada por operación a través de nuevas tomas. Las entregas se recuperan de la base. No ejecutar automáticamente dos veces una llamada de resultado desconocido.

**Estado volátil.** Tres colas con dos pendientes en total, un permiso, inventario de cuatro canales y una proyección de cabecera de evaluación. Cada pendiente conserva identificadores, toma, secuencia, plazos, huella de sesión interna y texto acotado. No almacena cookie, historial, prompt ni objetos de conexión. El perfil de despliegue y el manifiesto de medición no son datos clínicos.

## Evolución y vuelta segura

- `sqlite.rs::MIGRACIONES` enumera 26 scripts en orden explícito hasta `0017_reservas_operaciones.sql`. Conservarlo. Añadir `0018_ejecuciones.sql` (27, exclusión y barrera), `0019_contexto.sql` (28, catálogos, fijación y referencias) y `0020_evaluacion.sql` (29, metadatos y orden). Usar columnas explícitas, tablas STRICT, FK, CHECK y migración transaccional. Verificar `user_version` compatible en `Estado::con_base` antes de aceptar tráfico.
- Drenar y certificar ausencia de inferencia antigua antes de migrar. Conservar claves y huellas, poner a cero solo reservas antiguas conciliadas. Poblar versiones legadas y referencias solo desde trazas y hechos inequívocos. Si falta procedencia mantener el original, excluirlo de afirmaciones nuevas y registrar la limitación. Derivar antigüedad heredada de `creado_en` y orden estable por fecha e ID. No inventar tiempos de recepción históricos. Mantener el CHECK de estados de trabajos.
- Índices únicos parciales de reserva por `ambito` con `vence > 0` y de barrera sobre constante para estados ocupados. Liberar explícitamente vencidas conciliadas antes de insertar. Reusar `turnos_contexto`, PK de hechos y unicidad de orden. Indexar referencias por intento, intención y orden, ejecuciones por operación y secuencia, y FIFO de trabajos abiertos por manual, fecha y secuencia. Confirmar con `EXPLAIN QUERY PLAN`, filas leídas, espera y coste de escritura. Evitar índices redundantes.
- Antes de cada paso usar `sircle respaldar` (VACUUM INTO con destino nuevo). Ensayar ida, repetición y reversión en copia aislada con `integrity_check`, `foreign_key_check`, conteos, huellas, acuses, versiones y citas. Si no hubo nuevas escrituras restaurar copia verificada en volumen separado. Con escrituras posteriores, detener admisión, drenar, respaldar el estado actual y revertir lógica con lector compatible manteniendo extensiones. Para bajar esquema, archivar íntegramente las extensiones enlazadas, proyectar columnas heredadas en copia, verificar equivalencia y restauración inversa antes de conmutar. Impedir el descenso si hay barreras, trabajos manuales o datos que el lector anterior no representa. Nunca sustituir confirmaciones nuevas por un respaldo antiguo.
