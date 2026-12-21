mod fixtures;

use std::{fs, path::Path, process::Command};

use axum::http::StatusCode;
use fixtures::{Servidor, intento_lr};
use serde_json::json;
use sircle::sqlite;

const FUENTE: &str = "medsp1000/mededportal_3171/scenario1/evaluator/Pulmonary Embolism EKG.md";
const LR_ACTOR: &str = "medsp1000/mededportal_10181/scenario1/sp_actor/Case A-Asthma.md";
const LR_CONTROLADOR: &str = "medsp1000/mededportal_10181/scenario1/environment_controller/Case A-Asthma.md";

#[cfg(unix)]
#[test]
fn preparar_motor_solo_publica_marca_si_la_carga_no_genero_texto() {
    use std::os::unix::fs::PermissionsExt;

    let temporal = tempfile::tempdir().unwrap();
    let bin = temporal.path().join("bin");
    fs::create_dir(&bin).unwrap();
    let marca = temporal.path().join("marca");
    let instalar = |nombre, codigo: &str| {
        let destino = bin.join(nombre);
        fs::write(&destino, codigo).unwrap();
        fs::set_permissions(destino, fs::Permissions::from_mode(0o700)).unwrap();
    };
    instalar("ollama", "#!/bin/sh\nexec /bin/sleep 1\n");
    instalar("sleep", "#!/bin/sh\nexit 0\n");
    instalar("nginx", r#"#!/bin/sh
touch "$SIRCLE_MARCA_MOTOR_DIR/proxy"
while [ ! -f "$SIRCLE_MARCA_MOTOR_DIR/preparado.json" ]; do /bin/sleep 0.01; done
cat "$SIRCLE_MARCA_MOTOR_DIR/preparado.json"
"#);
    instalar("df", r#"#!/bin/sh
set -eu
if [ "$DISCO_KIB" = "desciende" ]; then
    anterior=$(cat "$SIRCLE_DF_CONTADOR" 2>/dev/null || echo 0)
    actual=$((anterior + 1))
    printf '%s\n' "$actual" > "$SIRCLE_DF_CONTADOR"
    if [ "$actual" -ge 3 ]; then disponible=4000000; else disponible=9000000; fi
else
    disponible=$DISCO_KIB
fi
printf 'Filesystem 1024-blocks Used Available Capacity Mounted on\n/dev/test 16777216 0 %s 0 /root/.ollama\n' "$disponible"
"#);
    instalar("cat", r#"#!/bin/sh
case "$1" in
    /sys/fs/cgroup/memory.max)
        if [ "$CUOTA" = "correcta" ]; then
            cuota=${SIRCLE_INFERENCIA_MIB:-7168}
            echo $((cuota * 1048576))
        else echo max; fi ;;
    /sys/fs/cgroup/memory.swap.max)
        if [ "${FALLO:-}" = swap_max ]; then echo 1; else echo 0; fi ;;
    /sys/fs/cgroup/memory.swap.current)
        if [ "${FALLO:-}" = swap_current ]; then echo 1; else echo 0; fi ;;
    /run/sircle/recursos/temperatura) echo "$TEMPERATURA" ;;
    /run/sircle/recursos/alimentacion)
        if [ "${FALLO:-}" = energia ] || [ "${FALLO:-}" = bateria_baja ]; then echo 0; else echo 1; fi ;;
    /run/sircle/recursos/bateria)
        if [ "${FALLO:-}" = bateria_baja ]; then echo 15; else echo 80; fi ;;
    *) exec /bin/cat "$@" ;;
esac
"#);
    instalar("awk", r#"#!/bin/sh
for argumento do archivo=$argumento; done
case "$archivo" in
    /sys/fs/cgroup/memory.events)
        if [ "${FALLO:-}" = oom ]; then
            printf 'oom 1\noom_kill 0\n' | /usr/bin/awk "$1"
        elif [ "${FALLO:-}" = oom_kill ]; then
            printf 'oom 0\noom_kill 1\n' | /usr/bin/awk "$1"
        else
            printf 'oom 0\noom_kill 0\n' | /usr/bin/awk "$1"
        fi ;;
    /proc/meminfo)
        printf 'MemTotal: 16777216 kB\nMemAvailable: %s kB\n' "$DISPONIBLE" | /usr/bin/awk "$1" "$2" "$3" ;;
    /proc/pressure/memory)
        printf 'full avg10=0.00\n' | /usr/bin/awk "$1" ;;
    /proc/self/mountinfo)
        [ "$TEMPERATURA" != "ausente" ] || exit 1
        case "${FALLO:-}" in
            energia_ausente)
                printf '1 0 0:22 /devices/thermal/temp /run/sircle/recursos/temperatura ro - sysfs sysfs rw\n' ;;
            origen_incorrecto)
                printf '1 0 0:22 /devices/thermal/temp /run/sircle/recursos/temperatura ro - tmpfs tmpfs rw\n2 0 0:22 /devices/power/online /run/sircle/recursos/alimentacion ro - tmpfs tmpfs rw\n' ;;
            sensor_escribible)
                printf '1 0 0:22 /devices/thermal/temp /run/sircle/recursos/temperatura rw - sysfs sysfs rw\n2 0 0:22 /devices/power/online /run/sircle/recursos/alimentacion rw - sysfs sysfs rw\n' ;;
            *)
                printf '1 0 0:22 /devices/thermal/temp /run/sircle/recursos/temperatura ro - sysfs sysfs rw\n2 0 0:22 /devices/power/online /run/sircle/recursos/alimentacion ro - sysfs sysfs rw\n' ;;
        esac | /usr/bin/awk "$1" "$2" "$3" "$4" "$5" ;;
    *) exec /usr/bin/awk "$@" ;;
esac
"#);
    instalar("curl", r#"#!/bin/sh
set -eu
datos=
while [ "$#" -gt 1 ]; do
    if [ "$1" = "-d" ]; then datos=$2; shift; fi
    shift
done
case "$1" in
    */_sircle/preflight-inferencia)
        [ "$PREFLIGHT" = "correcto" ] || exit 1
        for i in 1 2 3 4 5; do
            [ ! -f "$SIRCLE_MARCA_MOTOR_DIR/proxy" ] || exit 0
            /bin/sleep 0.01
        done
        exit 1 ;;
    */api/version) printf '{}' ;;
    */api/tags) printf '{"models":[{"name":"qwen3.5:4b","digest":"d8b0f5e9760cd1682034f292d7ef72ec46f432149be0df7574bf2d6e92e38c04"}]}' ;;
    */api/generate)
        printf '1\n' >> "$SIRCLE_GENERACIONES"
        printf '%s' "$datos" | jq -e '.prompt == "" and .stream == false' >/dev/null
        if [ "$GENERA" = "0" ]; then
            printf '{"model":"qwen3.5:4b","done":true,"done_reason":"load","response":"","eval_count":0}'
        else
            printf '{"model":"qwen3.5:4b","done":true,"done_reason":"stop","response":"texto","eval_count":1}'
        fi ;;
    *) exit 1 ;;
esac
"#);
    // El doble de jq cubre solo las consultas que prepara.sh usa en este
    // escenario. Así la prueba de la lógica de carga no depende del paquete jq
    // instalado en la imagen de Rust.
    instalar("jq", r#"#!/bin/sh
set -eu
consulta="$*"
case "$consulta" in
    *'.prompt == "" and .stream == false'*)
        entrada=$(cat)
        printf '%s' "$entrada" | /usr/bin/grep -Fq '"prompt":""' &&
            printf '%s' "$entrada" | /usr/bin/grep -Fq '"stream":false' ;;
    *'.models[] | select(.name==$modelo) | .digest'*)
        entrada=$(cat)
        if printf '%s' "$entrada" | /usr/bin/grep -Fq '"name":"qwen3.5:4b"'; then
            if [ "${FALLO:-}" = digest ]; then
                printf '%064d\n' 0
            else
                printf '%s\n' 'd8b0f5e9760cd1682034f292d7ef72ec46f432149be0df7574bf2d6e92e38c04'
            fi
        fi ;;
    *'.done == true and .model == $modelo'*)
        entrada=$(cat)
        printf '%s' "$entrada" | /usr/bin/grep -Fq '"done":true' &&
            printf '%s' "$entrada" | /usr/bin/grep -Fq '"model":"qwen3.5:4b"' &&
            printf '%s' "$entrada" | /usr/bin/grep -Fq '"done_reason":"load"' &&
            printf '%s' "$entrada" | /usr/bin/grep -Fq '"response":""' &&
            printf '%s' "$entrada" | /usr/bin/grep -Fq '"eval_count":0' ;;
    *'any(.models[]; .name == $modelo and .digest == $digest)'*)
        entrada=$(cat)
        printf '%s' "$entrada" | /usr/bin/grep -Fq '"name":"qwen3.5:4b"' &&
            printf '%s' "$entrada" | /usr/bin/grep -Fq '"digest":"d8b0f5e9760cd1682034f292d7ef72ec46f432149be0df7574bf2d6e92e38c04"' ;;
    *'{generacion:$generacion,modelo:$modelo,digest:$digest,instancia:$instancia,carga_sin_generacion:true}'*)
        generacion= modelo= digest= instancia=
        while [ "$#" -gt 0 ]; do
            if [ "$1" = "--arg" ] && [ "$#" -ge 3 ]; then
                case "$2" in
                    generacion) generacion=$3 ;;
                    modelo) modelo=$3 ;;
                    digest) digest=$3 ;;
                    instancia) instancia=$3 ;;
                esac
                shift 3
            else
                shift
            fi
        done
        printf '{"generacion":"%s","modelo":"%s","digest":"%s","instancia":"%s","carga_sin_generacion":true}\n' \
            "$generacion" "$modelo" "$digest" "$instancia" ;;
    *) printf 'Consulta jq no cubierta por el doble: %s\n' "$consulta" >&2; exit 2 ;;
esac
"#);
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("../inferencia/preparar.sh");
    let mut generaciones = Vec::new();
    let contador_disco = temporal.path().join("df-contador");
    let generaciones_archivo = temporal.path().join("generaciones");
    for (genera,cuota,disponible,temperatura,preflight,disco,perfil,fallo) in [
        ("0","correcta","12000000","60000","correcto","9000000","7168",""),
        ("1","correcta","12000000","60000","correcto","9000000","7168",""),
        ("0","ignorada","12000000","60000","correcto","9000000","7168",""),
        ("0","correcta","10000000","60000","correcto","9000000","7168",""),
        ("0","correcta","12000000","92000","correcto","9000000","7168",""),
        ("0","correcta","12000000","ausente","correcto","9000000","7168",""),
        ("0","correcta","12000000","60000","rechazado","9000000","7168",""),
        ("0","correcta","12000000","60000","correcto","9000000","7168",""),
        // El perfil seleccionado requiere más RAM disponible de la que informa
        // el anfitrión: el preflight debe rechazarlo aunque el modelo esté en caché.
        ("0","correcta","12000000","60000","correcto","9000000","11264",""),
        // El doble informa Qwen ya presente y agota el espacio entre la
        // comprobación inicial y la comprobación inmediatamente anterior a carga.
        ("0","correcta","12000000","60000","correcto","desciende","7168",""),
        ("0","correcta","12000000","60000","correcto","9000000","7168","swap_max"),
        ("0","correcta","12000000","60000","correcto","9000000","7168","swap_current"),
        ("0","correcta","12000000","60000","correcto","9000000","7168","oom"),
        ("0","correcta","12000000","60000","correcto","9000000","7168","oom_kill"),
        ("0","correcta","12000000","60000","correcto","9000000","7168","energia"),
        ("0","correcta","12000000","60000","correcto","9000000","7168","bateria_baja"),
        ("0","correcta","12000000","60000","correcto","9000000","7168","energia_ausente"),
        ("0","correcta","12000000","60000","correcto","9000000","7168","origen_incorrecto"),
        ("0","correcta","12000000","60000","correcto","9000000","7168","sensor_escribible"),
        ("0","correcta","12000000","60000","correcto","9000000","7168","digest"),
    ] {
        let _ = fs::remove_file(&contador_disco);
        let _ = fs::remove_file(&generaciones_archivo);
        let _ = fs::remove_file(marca.join("proxy"));
        let salida = Command::new("/bin/sh").arg(&script).env_clear()
            .env("PATH",format!("{}:/usr/bin:/bin",bin.display()))
            .env("GENERA",genera).env("CUOTA",cuota).env("DISPONIBLE",disponible).env("TEMPERATURA",temperatura)
            .env("PREFLIGHT",preflight).env("DISCO_KIB",disco).env("SIRCLE_INFERENCIA_MIB",perfil)
            .env("FALLO",fallo).env("SIRCLE_ALIMENTACION",if fallo=="bateria_baja" { "bateria" } else { "red" })
            .env("SIRCLE_DF_CONTADOR",&contador_disco).env("SIRCLE_GENERACIONES",&generaciones_archivo)
            .env("SIRCLE_MARCA_MOTOR_DIR",&marca).output().unwrap();
        assert!(salida.status.success());
        let stdout = String::from_utf8(salida.stdout).unwrap();
        let registro = stdout.lines().find_map(|l| serde_json::from_str::<serde_json::Value>(l).ok());
        if fallo.is_empty() && genera == "0" && cuota == "correcta" && disponible == "12000000" && temperatura=="60000" && preflight=="correcto" && disco=="9000000" && perfil=="7168" {
            let registro = registro.unwrap_or_else(|| panic!("{:?}", String::from_utf8_lossy(&salida.stderr)));
            assert_eq!(registro["carga_sin_generacion"],true);
            generaciones.push(registro["generacion"].as_str().unwrap().to_owned());
        } else {
            assert!(registro.is_none());
            assert!(String::from_utf8_lossy(&salida.stderr).contains("no disponible"));
            if fallo == "digest" {
                assert!(String::from_utf8_lossy(&salida.stderr).contains("huella inesperada"));
            }
        }
        if disco=="desciende" {
            assert_eq!(fs::read_to_string(&contador_disco).unwrap(), "3\n",
                "el doble devolvió el modelo en caché y el tercer preflight falló antes de cargar");
            assert!(!generaciones_archivo.exists(), "el perfil de disco insuficiente debe bloquear antes de cargar");
        }
        assert!(!marca.join("preparado.json").exists());
    }
    assert_ne!(generaciones[0],generaciones[1]);
}

#[tokio::test]
async fn migra_contexto_desde_27_sin_inventar_procedencia_y_preserva_la_copia() {
    let servidor = Servidor::nuevo();
    let (cookie, _) = servidor.entrar(intento_lr::ESTUDIANTE_LR).await;
    let alta = intento_lr::alta(&servidor, &cookie).await;
    let intento = alta.cuerpo["intento_id"].as_str().unwrap();
    intento_lr::resolver_pre(&servidor, intento);
    let mut ids = Vec::new();
    for clave in ["inequivoco", "discrepante", "sin-procedencia"] {
        let turno = servidor.peticion("POST", &format!("/api/intentos/{intento}/turnos"),
            Some(&cookie), Some(clave), Some(json!({"texto":"¿Desde cuándo comenzó?","sugerencia_id":"inicio"}))).await;
        assert_eq!(turno.estado, StatusCode::CREATED);
        ids.push(turno.cuerpo["turno_id"].as_str().unwrap().to_owned());
    }
    let mut db = sqlite::abrir_existente(&servidor.db).unwrap();
    fixtures::proyectar_trabajos_v28(&db);
    // Construir la entrada 27 en una copia de ensayo. Las tablas de 28 están
    // ausentes en la caracterización que precede a la migración.
    db.execute_batch("DROP TABLE IF EXISTS referencias_turno; DROP TABLE IF EXISTS intenciones_hechos;
        DROP TABLE IF EXISTS catalogo_intento; DROP TABLE IF EXISTS intenciones;
        DROP TABLE IF EXISTS catalogos; DROP TABLE IF EXISTS fichas_lr_verificadas; PRAGMA user_version=27;").unwrap();
    db.execute("UPDATE trazas_turno SET detalle=json_set(detalle,'$.hecho.linea',999) WHERE turno_id=?1",
        [&ids[1]]).unwrap();
    db.execute("UPDATE trazas_turno SET detalle=json_remove(detalle,'$.hecho') WHERE turno_id=?1",
        [&ids[2]]).unwrap();
    let lectura = |db: &rusqlite::Connection| {
        let mut consulta = db.prepare("SELECT t.id,t.respuesta,z.detalle,o.huella,o.respuesta FROM turnos t
            JOIN trazas_turno z ON z.turno_id=t.id
            JOIN operaciones o ON o.ambito=t.intento_id AND json_extract(o.respuesta,'$.turno_id')=t.id
            WHERE t.intento_id=?1 ORDER BY t.orden").unwrap();
        consulta.query_map([intento], |fila| Ok([
            fila.get::<_, String>(0)?, fila.get(1)?, fila.get(2)?, fila.get(3)?, fila.get(4)?,
        ])).unwrap().collect::<rusqlite::Result<Vec<_>>>().unwrap()
    };
    let recibos = lectura(&db);
    let temporal = tempfile::tempdir().unwrap();
    let respaldo = temporal.path().join("v27.sqlite");
    sqlite::respaldar(&servidor.db, &respaldo).unwrap();
    for _ in 0..2 {
        sqlite::migrar(&mut db).unwrap();
        assert_eq!(db.pragma_query_value(None, "user_version", |r| r.get::<_, i64>(0)).unwrap(), 29);
        let (orden, hecho): (i64, String) = db.query_row(
            "SELECT orden, hecho_id FROM referencias_turno WHERE intento_id=?1",
            [intento], |r| Ok((r.get(0)?,r.get(1)?)),
        ).unwrap();
        assert_eq!((orden, hecho.as_str()), (1, "lr-inicio"));
        assert_eq!(lectura(&db), recibos);
        assert_eq!(db.query_row("SELECT count(*) FROM pragma_foreign_key_check", [], |r| r.get::<_, i64>(0)).unwrap(), 0);
        assert_eq!(db.query_row("SELECT catalogo_version FROM catalogo_intento WHERE intento_id=?1", [intento],
            |r| r.get::<_, String>(0)).unwrap(), "legado-m01");
    }
    for sql in [
        "INSERT INTO referencias_turno (intento_id,orden,posicion,orden_antecedente) VALUES (?1,1,1,1)",
        "INSERT INTO referencias_turno (intento_id,orden,posicion,orden_antecedente) VALUES ('ajeno',2,1,1)",
        "UPDATE referencias_turno SET polaridad='negada' WHERE intento_id=?1",
    ] {
        let parametros = if sql.contains("?1") { &[intento][..] } else { &[][..] };
        assert!(db.execute(sql, rusqlite::params_from_iter(parametros)).is_err());
    }
    assert_eq!(db.execute(
        "INSERT INTO referencias_turno (intento_id,orden,posicion,orden_antecedente) VALUES (?1,2,1,1)",
        [intento],
    ).unwrap(), 1);
    let plan: String = db.query_row(
        "EXPLAIN QUERY PLAN SELECT orden FROM referencias_turno WHERE intento_id=?1 AND intencion_id=?2
         ORDER BY orden DESC LIMIT 3",
        [intento, "inicio"], |r| r.get(3),
    ).unwrap();
    assert!(plan.contains("referencias_intencion_orden"), "{plan}");
    println!("EVIDENCIA_T045 {plan}");
    assert_eq!(recibos.len(), 3);
    let copia = sqlite::abrir_existente(&respaldo).unwrap();
    assert_eq!(copia.pragma_query_value(None, "user_version", |r| r.get::<_, i64>(0)).unwrap(), 27);
    assert_eq!(copia.query_row("PRAGMA integrity_check", [], |r| r.get::<_, String>(0)).unwrap(), "ok");
    assert_eq!(lectura(&copia), recibos);
}

#[test]
fn una_preparacion_invalida_conserva_el_catalogo_anterior() {
    let temporal = tempfile::tempdir().unwrap();
    let datos = temporal.path().join("datos");
    let db = temporal.path().join("prueba.sqlite");
    copiar(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../datos/medsp1000"),
        &datos.join("medsp1000"),
    );

    let preparar = || {
        Command::new(env!("CARGO_BIN_EXE_sircle"))
            .arg("preparar")
            .arg("--db").arg(&db)
            .arg("--fuentes").arg(&datos)
            .output().unwrap()
    };

    let primera = preparar();
    assert!(primera.status.success(), "{}", String::from_utf8_lossy(&primera.stderr));
    let antes = inventario(&db);
    assert_eq!(antes.len(), 14);
    registrar("original", &antes);

    let segunda = preparar();
    assert!(segunda.status.success(), "{}", String::from_utf8_lossy(&segunda.stderr));
    assert_eq!(primera.stdout, segunda.stdout);
    let repeticion = inventario(&db);
    assert_eq!(antes, repeticion);
    registrar("repeticion", &repeticion);

    let archivo = datos.join(FUENTE);
    let contenido = fs::read(&archivo).unwrap();
    fs::remove_file(&archivo).unwrap();
    for (estado, motivo) in [("ausente", "No se pudo leer"), ("invalida", "no contiene texto UTF-8 válido")] {
        let fallo = preparar();
        assert!(!fallo.status.success());
        let error = String::from_utf8(fallo.stderr).unwrap();
        assert!(error.replace('\\', "/").contains(FUENTE) && error.contains(motivo), "{error}");
        println!("ERROR\t{estado}\t{}", error.lines().next().unwrap());

        let despues = inventario(&db);
        assert_eq!(antes, despues);
        registrar(estado, &despues);
        if estado == "ausente" {
            fs::write(&archivo, [0xff]).unwrap();
        }
    }
    fs::write(&archivo, contenido).unwrap();

    for (fuente, pasaje, motivo) in [
        (LR_ACTOR, "Vitals: BP 148/85 HR 102", "No se encontró el triaje inicial"),
        (LR_CONTROLADOR, "initial EKG (sinus tachycardia)", "No se encontró el pasaje del ECG inicial"),
        (LR_ACTOR, "Family Hx: unknown, patient was adopted.", "Falta el pasaje del hecho"),
        (LR_ACTOR, "Chief Complaint: Shortness of breath.", "No se verificaron los pasajes"),
    ] {
        let ruta = datos.join(fuente);
        let original = fs::read_to_string(&ruta).unwrap();
        assert!(original.contains(pasaje), "{fuente}");
        fs::write(&ruta, original.replace(pasaje, "Pasaje omitido para la prueba")).unwrap();
        let fallo = preparar();
        assert!(!fallo.status.success(), "Se activó una versión incompleta de {fuente}");
        let error = String::from_utf8(fallo.stderr).unwrap();
        assert!(error.replace('\\', "/").contains(fuente) && error.contains(motivo), "{error}");
        assert_eq!(inventario(&db), antes);
        fs::write(ruta, original).unwrap();
    }
}

fn copiar(origen: &Path, destino: &Path) {
    fs::create_dir_all(destino).unwrap();
    for entrada in fs::read_dir(origen).unwrap() {
        let entrada = entrada.unwrap();
        let destino = destino.join(entrada.file_name());
        if entrada.file_type().unwrap().is_dir() {
            copiar(&entrada.path(), &destino);
        } else {
            fs::copy(entrada.path(), destino).unwrap();
        }
    }
}

fn inventario(ruta: &Path) -> Vec<String> {
    let conexion = sqlite::abrir_existente(ruta).unwrap();
    for (tabla, esperado) in [
        ("escenarios", 3), ("fuentes", 14), ("revisiones_fuente", 14),
        ("versiones_clinicas WHERE estado='pendiente'", 3),
        ("versiones_fuentes JOIN versiones_clinicas v ON v.id=version_clinica_id WHERE v.estado='pendiente'", 14),
    ] {
        let total: i64 = conexion
            .query_row(&format!("SELECT count(*) FROM {tabla}"), [], |fila| fila.get(0))
            .unwrap();
        assert_eq!(total, esperado, "{tabla}");
    }
    let mut consulta = conexion.prepare(
        "SELECT f.escenario_id || char(9) || f.id || char(9) || r.id || char(9) ||
                v.id || char(9) || v.version || char(9) || f.rol || char(9) ||
                f.ruta || char(9) || r.sha256 || char(9) || v.estado
         FROM versiones_fuentes vf
         JOIN fuentes f ON f.id = vf.fuente_id
         JOIN revisiones_fuente r ON r.id = vf.revision_fuente_id
         JOIN versiones_clinicas v ON v.id = vf.version_clinica_id
         WHERE v.estado='pendiente' ORDER BY f.escenario_id, f.ruta",
    ).unwrap();
    consulta.query_map([], |fila| fila.get(0)).unwrap().collect::<Result<_, _>>().unwrap()
}

fn registrar(etapa: &str, inventario: &[String]) {
    for fila in inventario {
        println!("INVENTARIO\t{etapa}\t{fila}");
    }
}
