use std::{fs::File, io::{self, Read}, path::Path, time::{Duration, Instant}};

use serde::Deserialize;

const MIB: u64 = 1024 * 1024;
const MAX_LECTURA: u64 = 65_536;
const MAX_CGROUP_HTTP: u64 = 4096;
const RUTA: &str = "/run/sircle/recursos";
const FRESCURA: Duration = Duration::from_secs(2);
const GRUPO_PROPIO: &str = "/sys/fs/cgroup";
const MARCA_INIT: &str = ".sircle-cuota-init";
const BOOT_ID: &str = "/proc/sys/kernel/random/boot_id";

#[derive(Clone, Copy)]
pub(crate) struct Muestra {
    pub(crate) adquirida: Instant,
    disponible: u64,
    temperatura: u64,
    psi: f64,
    memoria_motor: u64,
    cuota_motor: u64,
    energia: bool,
    sin_intercambio_ni_oom: bool,
}

#[cfg(test)]
impl Muestra {
    pub(crate) fn sana(adquirida:Instant) -> Self {
        Self { adquirida,disponible:3072*MIB,temperatura:60_000,psi:0.0,memoria_motor:4096*MIB,
            cuota_motor:5120*MIB,energia:true,sin_intercambio_ni_oom:true }
    }
}

#[cfg(feature = "dobles-m02")]
impl Muestra {
    pub(crate) fn sana_para_doble(adquirida: Instant) -> Self {
        Self {
            adquirida,
            disponible: 12 * 1024 * MIB,
            temperatura: 45_000,
            psi: 0.0,
            memoria_motor: 4096 * MIB,
            cuota_motor: 5120 * MIB,
            energia: true,
            sin_intercambio_ni_oom: true,
        }
    }
}

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ContadoresCgroup {
    #[serde(rename = "memory.current")]
    memoria_actual: String,
    #[serde(rename = "memory.max")]
    memoria_max: String,
    #[serde(rename = "memory.events")]
    eventos: String,
    #[serde(rename = "memory.swap.current")]
    intercambio_actual: String,
    #[serde(rename = "memory.swap.max")]
    intercambio_max: String,
}

impl ContadoresCgroup {
    fn verificar(&self, cuota: u64) -> Option<(u64, bool)> {
        if entero(self.memoria_max.trim())? != cuota || entero(self.intercambio_max.trim())? != 0 {
            return None;
        }
        let estable = entero(self.intercambio_actual.trim())? == 0 && eventos_sin_oom(&self.eventos)?;
        Some((entero(self.memoria_actual.trim())?, estable))
    }
}

pub(crate) async fn contadores_remotos(url: &str, instancia: &str) -> Option<ContadoresCgroup> {
    use std::sync::OnceLock;

    static CLIENTE: OnceLock<Option<reqwest::Client>> = OnceLock::new();
    if !id_instancia(instancia) { return None; }
    let cliente = CLIENTE.get_or_init(|| reqwest::Client::builder().no_proxy()
        .redirect(reqwest::redirect::Policy::none()).timeout(Duration::from_millis(500)).build().ok()).as_ref()?;
    let respuesta = cliente.get(url).header(reqwest::header::CACHE_CONTROL, "no-cache").send().await.ok()?;
    let exitoso = respuesta.status().is_success();
    let id = respuesta.headers().get("x-sircle-instancia").and_then(|v| v.to_str().ok());
    let cache = respuesta.headers().get(reqwest::header::CACHE_CONTROL).and_then(|v| v.to_str().ok());
    let tipo = respuesta.headers().get(reqwest::header::CONTENT_TYPE).and_then(|v| v.to_str().ok());
    let longitud = validar_cabeceras_cgroup(exitoso, id, cache, tipo, respuesta.content_length(), instancia)?;
    let cuerpo = respuesta.bytes().await.ok()?;
    leer_cuerpo_cgroup(&cuerpo, longitud)
}

fn validar_cabeceras_cgroup(
    exitoso: bool, id: Option<&str>, cache: Option<&str>, tipo: Option<&str>,
    longitud: Option<u64>, esperado: &str,
) -> Option<u64> {
    if !exitoso || id != Some(esperado) || cache != Some("no-store") || tipo != Some("application/json")
    {
        return None;
    }
    longitud.filter(|n| (1..=MAX_CGROUP_HTTP).contains(n))
}

fn leer_cuerpo_cgroup(cuerpo: &[u8], longitud: u64) -> Option<ContadoresCgroup> {
    if longitud != cuerpo.len() as u64 { return None; }
    serde_json::from_slice(cuerpo).ok()
}

impl Muestra {
    pub(crate) fn permite_preparar(&self, pausado: bool) -> bool {
        self.permite_preparar_en(pausado, Instant::now())
    }

    fn permite_preparar_en(&self, pausado: bool, ahora: Instant) -> bool {
        let minimo = self.cuota_motor.saturating_add((1024 + 2048) * MIB);
        let fresca = ahora.checked_duration_since(self.adquirida)
            .is_some_and(|edad| edad <= FRESCURA);
        fresca && self.disponible >= minimo
            && self.temperatura < 92_000 && (!pausado || self.temperatura <= 65_000)
            && self.psi < 5.0 && self.energia && self.sin_intercambio_ni_oom
            && u128::from(self.memoria_motor) * 100 <= u128::from(self.cuota_motor) * 95
    }
}

pub(crate) fn registrar_cuota_init(db: &Path) -> io::Result<bool> {
    let ruta = db.with_file_name(MARCA_INIT);
    match std::fs::remove_file(&ruta) {
        Ok(()) => (),
        Err(e) if e.kind() == io::ErrorKind::NotFound => (),
        Err(e) => return Err(e),
    }
    if !cgroup(&leer("/proc/self/mountinfo")?, Path::new(GRUPO_PROPIO), 256 * MIB)
        .is_some_and(|(_, estable)| estable)
    {
        return Ok(false);
    }
    let temporal = ruta.with_extension("tmp");
    std::fs::write(&temporal, leer(BOOT_ID)?)?;
    std::fs::rename(temporal, ruta)?;
    Ok(true)
}

pub(crate) fn cuota_init_verificada(db: &Path) -> bool {
    leer(db.with_file_name(MARCA_INIT)).ok().zip(leer(BOOT_ID).ok())
        .is_some_and(|(marca, vigente)| marca == vigente)
}

pub(crate) fn espacio_sqlite(db: &Path) -> bool {
    let Ok(base) = std::fs::metadata(db) else { return false };
    let mut wal = db.as_os_str().to_os_string();
    wal.push("-wal");
    let wal = match std::fs::metadata(wal) {
        Ok(archivo) => archivo.len(),
        Err(e) if e.kind() == io::ErrorKind::NotFound => 0,
        Err(_) => return false,
    };
    let Ok(salida) = std::process::Command::new("df").arg("-Pk").arg("--").arg(db).output() else {
        return false;
    };
    if !salida.status.success() { return false; }
    // Espacio para otra copia de base y WAL, más 64 MiB de crecimiento.
    let minimo = base.len().saturating_add(wal).saturating_add(64 * MIB);
    std::str::from_utf8(&salida.stdout).ok().and_then(|texto| {
        let mut lineas = texto.lines();
        lineas.next()?;
        let linea = lineas.next()?;
        if lineas.next().is_some() { return None; }
        entero(linea.split_whitespace().nth(3)?)?.checked_mul(1024)
    }).is_some_and(|disponible| disponible >= minimo)
}

pub(crate) struct Guardia {
    ultima: Option<Instant>,
    validas: u8,
    presion: u8,
    ocupacion: u8,
    motivo: &'static str,
    pausado: bool,
}

impl Guardia {
    pub(crate) fn nueva(pausado: bool) -> Self {
        Self { ultima:None,validas:0,presion:0,ocupacion:0,motivo:"sensores_sin_verificar",pausado }
    }

    pub(crate) fn observar(&mut self, lectura: Option<Muestra>, ahora: Instant) {
        let Some(muestra) = lectura.filter(|m| ahora.checked_duration_since(m.adquirida).is_some_and(|edad| edad<=FRESCURA)
            && self.ultima.is_none_or(|anterior| m.adquirida>anterior)) else {
            self.validas=0;
            self.presion=0;
            self.ocupacion=0;
            self.motivo="sensores_sin_verificar";
            return;
        };
        if self.ultima.is_none_or(|anterior| muestra.adquirida.duration_since(anterior)>FRESCURA) {
            self.validas=0;
            self.presion=0;
            self.ocupacion=0;
        }
        self.ultima=Some(muestra.adquirida);
        let presion_alta = muestra.psi >= 5.0;
        let motor_saturado = u128::from(muestra.memoria_motor) * 100 > u128::from(muestra.cuota_motor) * 95;
        self.presion = consecutivas(self.presion, presion_alta);
        self.ocupacion = consecutivas(self.ocupacion, motor_saturado);
        let causa=if muestra.disponible<2048*MIB { Some("margen_ram") }
            else if muestra.temperatura>=92_000 { Some("temperatura") }
            else if !muestra.energia { Some("alimentacion") }
            else if !muestra.sin_intercambio_ni_oom { Some("intercambio_u_oom") }
            else if self.presion==2 { Some("presion_memoria") }
            else if self.ocupacion==2 { Some("cuota_inferencia") }
            else if self.pausado && muestra.temperatura > 65_000 { Some("espera_termica") }
            else { None };
        let recuperada = self.validas == 2 || (!presion_alta && !motor_saturado);
        self.validas = consecutivas(self.validas, causa.is_none() && recuperada);
        if let Some(causa)=causa { self.motivo=causa; }
    }

    pub(crate) fn impedimento(&self, ahora: Instant) -> Option<&'static str> {
        let vigente=self.ultima.and_then(|anterior| ahora.checked_duration_since(anterior)).is_some_and(|edad| edad<=FRESCURA);
        if !vigente { Some("sensores_sin_verificar") }
        else if self.validas<2 { Some(self.motivo) }
        else { None }
    }
}

fn consecutivas(anterior: u8, cumple: bool) -> u8 {
    if cumple { (anterior+1).min(2) } else { 0 }
}

pub(crate) fn adquirir(
    adquirida: Instant, cuota_motor_mib: u64, red_requerida: bool,
    frontend: &ContadoresCgroup, motor: &ContadoresCgroup,
) -> Option<Muestra> {
    let mounts=leer("/proc/self/mountinfo").ok()?;
    let ruta=Path::new(RUTA);
    let disponible=memoria_disponible(&leer("/proc/meminfo").ok()?)?;
    let psi=presion_memoria(&leer("/proc/pressure/memory").ok()?)?;
    let temperatura=sensor(&mounts,&ruta.join("temperatura"),"sysfs","temp")?;
    if temperatura==0 || temperatura>150_000 { return None; }
    let red=sensor(&mounts,&ruta.join("alimentacion"),"sysfs","online")?;
    if red>1 { return None; }
    let energia=if red==1 { true } else if red_requerida { false } else {
        let carga=sensor(&mounts,&ruta.join("bateria"),"sysfs","capacity")?;
        (16..=100).contains(&carga)
    };
    let cuota_motor=cuota_motor_mib.checked_mul(MIB)?;
    let backend=cgroup(&mounts,Path::new(GRUPO_PROPIO),512*MIB)?;
    let frontend=frontend.verificar(256*MIB)?;
    let motor=motor.verificar(cuota_motor)?;
    Some(Muestra { adquirida,disponible,temperatura,psi,memoria_motor:motor.0,cuota_motor,energia,
        sin_intercambio_ni_oom:backend.1 && frontend.1 && motor.1 })
}

pub(crate) fn id_instancia(id: &str) -> bool {
    id.len() == 12 && id.bytes().all(|c| c.is_ascii_hexdigit())
}

fn cgroup(mounts:&str,ruta:&Path,cuota:u64) -> Option<(u64,bool)> {
    origen(mounts,ruta,"cgroup2","")?;
    let leer_campo=|nombre| {
        let archivo=ruta.join(nombre);
        leer(archivo).ok()
    };
    ContadoresCgroup {
        memoria_actual:leer_campo("memory.current")?,
        memoria_max:leer_campo("memory.max")?,
        eventos:leer_campo("memory.events")?,
        intercambio_actual:leer_campo("memory.swap.current")?,
        intercambio_max:leer_campo("memory.swap.max")?,
    }.verificar(cuota)
}

fn sensor(mounts:&str,ruta:&Path,fs:&str,archivo:&str) -> Option<u64> {
    origen(mounts,ruta,fs,archivo)?;
    entero(leer(ruta).ok()?.trim())
}

fn origen<'a>(mounts:&'a str,ruta:&Path,sistema:&str,archivo:&str) -> Option<&'a Path> {
    mounts.lines().rev().find_map(|linea| {
        let (montaje,origen)=linea.split_once(" - ")?;
        let mut campos=montaje.split_whitespace().skip(3);
        let raiz=Path::new(campos.next()?);
        let destino=Path::new(campos.next()?);
        let opciones=campos.next()?;
        let archivo_valido=archivo.is_empty() || {
            let nombre=raiz.file_name()?.to_str()?;
            nombre==archivo || (archivo=="temp"
                && nombre.strip_prefix("temp").and_then(|n| n.strip_suffix("_input"))
                    .is_some_and(|n| !n.is_empty() && n.bytes().all(|b|b.is_ascii_digit())))
        };
        (destino==ruta && archivo_valido
            && origen.split_whitespace().next()?==sistema && opciones.split(',').any(|opcion| opcion=="ro")).then_some(raiz)
    })
}

fn entero(texto:&str) -> Option<u64> {
    (!texto.is_empty() && texto.bytes().all(|b| b.is_ascii_digit())).then(|| texto.parse().ok()).flatten()
}

fn memoria_disponible(texto:&str) -> Option<u64> {
    let mut total=None;
    let mut disponible=None;
    for linea in texto.lines() {
        let campos=linea.split_whitespace().collect::<Vec<_>>();
        let destino=match campos.first().copied() {
            Some("MemTotal:") => &mut total,
            Some("MemAvailable:") => &mut disponible,
            _ => continue,
        };
        let [_,numero,"kB"]=campos.as_slice() else { return None };
        if destino.replace(entero(numero)?.checked_mul(1024)?).is_some() { return None; }
    }
    let total=total.filter(|n| *n>0)?;
    disponible.filter(|n| *n<=total)
}

fn presion_memoria(texto:&str) -> Option<f64> {
    let mut valor=None;
    for linea in texto.lines().filter(|linea| linea.split_whitespace().next()==Some("full")) {
        let mut nombres=std::collections::HashSet::new();
        let mut promedio=None;
        for campo in linea.split_whitespace().skip(1) {
            let (nombre,dato)=campo.split_once('=')?;
            if nombre.is_empty() || dato.is_empty() || !nombres.insert(nombre) { return None; }
            if nombre=="avg10" {
                promedio=Some(dato.parse::<f64>().ok().filter(|n| (0.0..=100.0).contains(n))?);
            }
        }
        let nuevo=promedio?;
        if valor.replace(nuevo).is_some() { return None; }
    }
    valor
}

fn eventos_sin_oom(texto:&str) -> Option<bool> {
    let mut nombres=std::collections::HashSet::new();
    let mut oom=None;
    let mut oom_kill=None;
    for linea in texto.lines() {
        let campos=linea.split_whitespace().collect::<Vec<_>>();
        let [nombre,valor]=campos.as_slice() else { return None };
        if !nombres.insert(*nombre) { return None; }
        let valor=entero(valor)?;
        match *nombre {
            "oom" => oom=Some(valor),
            "oom_kill" => oom_kill=Some(valor),
            _ => (),
        }
    }
    Some(oom?==0 && oom_kill?==0)
}

fn leer(ruta:impl AsRef<Path>) -> io::Result<String> {
    let mut texto=String::new();
    File::open(ruta)?.take(MAX_LECTURA+1).read_to_string(&mut texto)?;
    if texto.len() as u64>MAX_LECTURA || texto.is_empty() {
        return Err(io::Error::new(io::ErrorKind::InvalidData,"Lectura ausente o fuera de límite"));
    }
    Ok(texto)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn sana(adquirida:Instant) -> Muestra { Muestra::sana(adquirida) }

    #[test]
    fn exige_dos_muestras_nuevas_y_no_renueva_una_lectura_repetida() {
        let t=Instant::now();
        let tiempo=|s| t+Duration::from_secs(s);
        let mut guardia=Guardia::nueva(false);
        assert_eq!(guardia.impedimento(t),Some("sensores_sin_verificar"));
        guardia.observar(Some(sana(t)),t);
        assert!(guardia.impedimento(t).is_some());
        guardia.observar(Some(sana(tiempo(1))),tiempo(1));
        assert_eq!(guardia.impedimento(tiempo(1)),None);
        assert!(guardia.impedimento(tiempo(4)).is_some());
        guardia.observar(Some(sana(tiempo(1))),tiempo(2));
        guardia.observar(Some(sana(tiempo(3))),tiempo(2));
        assert!(guardia.impedimento(tiempo(2)).is_some());
        guardia.observar(Some(sana(tiempo(3))),tiempo(3));
        assert!(guardia.impedimento(tiempo(3)).is_some());
        guardia.observar(Some(sana(tiempo(4))),tiempo(4));
        assert_eq!(guardia.impedimento(tiempo(4)),None);
    }

    #[test]
    fn una_fuente_ausente_futura_o_vencida_cierra_el_despacho() {
        let t=Instant::now();
        let tiempo=|s| t+Duration::from_secs(s);
        let mut guardia=Guardia::nueva(false);
        assert_eq!(guardia.impedimento(t),Some("sensores_sin_verificar"));

        // La marca de adquisición no puede estar después del instante de lectura.
        guardia.observar(Some(sana(tiempo(1))),t);
        assert_eq!(guardia.impedimento(t),Some("sensores_sin_verificar"));

        // Una muestra con más de dos segundos de antigüedad tampoco abre la guarda.
        guardia.observar(Some(sana(t)),tiempo(3));
        assert_eq!(guardia.impedimento(tiempo(3)),Some("sensores_sin_verificar"));

        // Tras recuperar el sensor se exigen dos muestras distintas y recientes.
        guardia.observar(Some(sana(tiempo(4))),tiempo(4));
        assert_eq!(guardia.impedimento(tiempo(4)),Some("sensores_sin_verificar"));
        guardia.observar(Some(sana(tiempo(5))),tiempo(5));
        assert_eq!(guardia.impedimento(tiempo(5)),None);
        assert_eq!(guardia.impedimento(tiempo(8)),Some("sensores_sin_verificar"));
    }

    #[test]
    fn perder_la_fuente_durante_la_actividad_exige_dos_lecturas_para_reabrir() {
        let t=Instant::now();
        let tiempo=|s| t+Duration::from_secs(s);
        let mut guardia=Guardia::nueva(false);
        guardia.observar(Some(sana(t)),t);
        guardia.observar(Some(sana(tiempo(1))),tiempo(1));
        assert_eq!(guardia.impedimento(tiempo(1)),None);

        guardia.observar(None,tiempo(2));
        assert_eq!(guardia.impedimento(tiempo(2)),Some("sensores_sin_verificar"));
        guardia.observar(Some(sana(tiempo(3))),tiempo(3));
        assert_eq!(guardia.impedimento(tiempo(3)),Some("sensores_sin_verificar"));
        guardia.observar(Some(sana(tiempo(4))),tiempo(4));
        assert_eq!(guardia.impedimento(tiempo(4)),None);
    }

    #[test]
    fn protege_por_presion_consecutiva_y_aplica_la_puerta_termica() {
        let t=Instant::now();
        let tiempo=|s| t+Duration::from_secs(s);
        let mut guardia=Guardia::nueva(true);
        guardia.observar(Some(sana(t)),t);
        guardia.observar(Some(sana(tiempo(1))),tiempo(1));
        guardia.observar(Some(Muestra { psi:5.0,..sana(tiempo(2)) }),tiempo(2));
        assert_eq!(guardia.impedimento(tiempo(2)),None);
        guardia.observar(Some(Muestra { psi:5.0,..sana(tiempo(3)) }),tiempo(3));
        assert_eq!(guardia.impedimento(tiempo(3)),Some("presion_memoria"));
        for s in 4..=5 { guardia.observar(Some(Muestra { temperatura:65_001,..sana(tiempo(s)) }),tiempo(s)); }
        assert_eq!(guardia.impedimento(tiempo(5)),Some("espera_termica"));
        guardia.observar(Some(Muestra { temperatura:92_000,..sana(tiempo(6)) }),tiempo(6));
        assert_eq!(guardia.impedimento(tiempo(6)),Some("temperatura"));
        guardia.observar(Some(sana(tiempo(7))),tiempo(7));
        assert_eq!(guardia.impedimento(tiempo(7)),Some("temperatura"));
        guardia.observar(Some(sana(tiempo(8))),tiempo(8));
        assert_eq!(guardia.impedimento(tiempo(8)),None);
    }

    #[test]
    fn protege_por_cuota_sostenida_sobre_95_por_ciento_y_recupera_con_dos_muestras() {
        let t=Instant::now();
        let tiempo=|s| t+Duration::from_secs(s);
        let cuota=100*MIB;
        let muestra=|adquirida, memoria_motor| Muestra {
            adquirida,memoria_motor,cuota_motor:cuota,..sana(adquirida)
        };
        let mut guardia=Guardia::nueva(false);
        guardia.observar(Some(muestra(t,95*MIB)),t);
        guardia.observar(Some(muestra(tiempo(1),95*MIB)),tiempo(1));
        assert_eq!(guardia.impedimento(tiempo(1)),None,"exactamente 95 % no excede el umbral");

        guardia.observar(Some(muestra(tiempo(2),95*MIB+1)),tiempo(2));
        assert_eq!(guardia.impedimento(tiempo(2)),None,"la primera muestra alta no suspende");
        guardia.observar(Some(muestra(tiempo(3),95*MIB+1)),tiempo(3));
        assert_eq!(guardia.impedimento(tiempo(3)),Some("cuota_inferencia"));

        guardia.observar(Some(muestra(tiempo(4),95*MIB)),tiempo(4));
        assert_eq!(guardia.impedimento(tiempo(4)),Some("cuota_inferencia"),"una muestra normal no reabre");
        guardia.observar(Some(muestra(tiempo(5),95*MIB)),tiempo(5));
        assert_eq!(guardia.impedimento(tiempo(5)),None,"dos muestras válidas consecutivas permiten volver");
    }

    #[test]
    fn acepta_solo_el_seudoarchivo_con_montaje_de_solo_lectura() {
        let ruta=Path::new("/run/sircle/recursos/temperatura");
        let valido="41 40 0:23 /devices/virtual/thermal/thermal_zone0/temp /run/sircle/recursos/temperatura ro,nosuid - sysfs sysfs rw";
        assert!(origen(valido,ruta,"sysfs","temp").is_some());
        let hwmon="41 40 0:23 /devices/platform/coretemp.0/hwmon/hwmon5/temp1_input /run/sircle/recursos/temperatura ro,nosuid - sysfs sysfs rw";
        assert!(origen(hwmon,ruta,"sysfs","temp").is_some());
        assert!(origen(&hwmon.replace("temp1_input", "temp1_label"),ruta,"sysfs","temp").is_none());
        assert!(origen(valido,ruta,"cgroup2","temp").is_none());
        assert!(origen(&valido.replace(" ro,"," rw,"),ruta,"sysfs","temp").is_none());
        assert!(origen(valido,ruta,"sysfs","capacity").is_none());
        let cgroup="1145 1144 0:32 / /sys/fs/cgroup ro,nosuid,nodev - cgroup2 cgroup rw";
        assert!(origen(cgroup,Path::new("/sys/fs/cgroup"),"cgroup2","").is_some());
        assert!(origen(&cgroup.replace(" ro,"," rw,"),Path::new("/sys/fs/cgroup"),"cgroup2","").is_none());
    }

    #[test]
    fn preflight_rechaza_contadores_de_otra_instancia_y_margen_insuficiente() {
        assert!(!Muestra::sana(Instant::now()).permite_preparar(false));
        let apta = Muestra { disponible: 8192 * MIB, ..Muestra::sana(Instant::now()) };
        assert!(apta.permite_preparar(false));
        assert!(!Muestra { disponible: apta.disponible - 1, ..apta }.permite_preparar(false));
    }

    #[test]
    fn contadores_remotos_exigen_identidad_cache_longitud_y_cuerpo_exactos() {
        let id="0123456789ab";
        let cuerpo=serde_json::to_vec(&serde_json::json!({
            "memory.current":"1024\n","memory.max":"268435456\n","memory.events":"oom 0\noom_kill 0\n",
            "memory.swap.current":"0\n","memory.swap.max":"0\n",
        })).unwrap();
        let longitud = Some(cuerpo.len() as u64);
        let valido = validar_cabeceras_cgroup(true, Some(id), Some("no-store"),
            Some("application/json"), longitud, id).unwrap();
        assert!(leer_cuerpo_cgroup(&cuerpo, valido).is_some());
        assert!(leer_cuerpo_cgroup(&cuerpo, valido + 1).is_none());
        assert!(validar_cabeceras_cgroup(true, Some("1123456789ab"), Some("no-store"),
            Some("application/json"), longitud, id).is_none());
        assert!(validar_cabeceras_cgroup(true, Some(id), Some("max-age=0"),
            Some("application/json"), longitud, id).is_none());
        assert!(validar_cabeceras_cgroup(true, Some(id), Some("no-store"),
            Some("application/json"), Some(MAX_CGROUP_HTTP + 1), id).is_none());
        assert!(validar_cabeceras_cgroup(true, Some(id), Some("no-store"),
            Some("text/plain"), longitud, id).is_none());
        assert!(validar_cabeceras_cgroup(false, Some(id), Some("no-store"),
            Some("application/json"), longitud, id).is_none());
    }

    #[test]
    fn preflight_rechaza_motor_por_encima_del_95_por_ciento_de_su_cuota() {
        let ahora=Instant::now();
        let cuota=5120*MIB;
        let base=Muestra { adquirida:ahora,disponible:8192*MIB,cuota_motor:cuota,
            memoria_motor:cuota*95/100,..sana(ahora) };
        assert!(base.permite_preparar_en(false,ahora),"la frontera del 95 % sigue dentro del presupuesto");
        assert!(!Muestra { memoria_motor:base.memoria_motor+1,..base }.permite_preparar_en(false,ahora),
            "una lectura superior al 95 % no permite cargar ni despachar");
    }

    #[test]
    fn preflight_rechaza_muestras_futuras_y_vencidas() {
        let ahora=Instant::now();
        let apta = |adquirida| Muestra {
            adquirida,
            disponible: 10_240 * MIB,
            ..Muestra::sana(adquirida)
        };
        assert!(apta(ahora).permite_preparar_en(false,ahora));
        assert!(!apta(ahora+Duration::from_secs(1)).permite_preparar_en(false,ahora));
        assert!(!apta(ahora).permite_preparar_en(false,ahora+FRESCURA+Duration::from_millis(1)));
    }

    #[test]
    fn preflight_rechaza_energia_swap_y_oom_inseguros() {
        let ahora=Instant::now();
        let apta=Muestra { disponible: 10_240 * MIB, ..Muestra::sana(ahora) };
        assert!(apta.permite_preparar_en(false,ahora));
        assert!(!Muestra { energia:false,..apta }.permite_preparar_en(false,ahora));
        assert!(!Muestra { sin_intercambio_ni_oom:false,..apta }.permite_preparar_en(false,ahora));
    }

    #[test]
    fn preflight_escala_el_margen_con_la_cuota_seleccionada() {
        let caso = |cuota_mib, disponible_mib| Muestra {
            disponible: disponible_mib * MIB,
            cuota_motor: cuota_mib * MIB,
            ..Muestra::sana(Instant::now())
        };

        assert!(caso(5120, 8192).permite_preparar(false));
        assert!(!caso(5120, 8191).permite_preparar(false));

        // El margen se calcula con la cuota seleccionada y los demás servicios.
        assert!(!caso(11_264, 12_288).permite_preparar(false));
        assert!(caso(11_264, 14_336).permite_preparar(false));
        assert!(!caso(11_264, 14_335).permite_preparar(false));
    }

    #[test]
    fn rechaza_memoria_y_contadores_incompletos_o_ambiguos() {
        assert_eq!(memoria_disponible("MemTotal: 1000 kB\nMemAvailable: 500 kB\n"),Some(512_000));
        assert_eq!(memoria_disponible("MemTotal: 1000 kB\nMemAvailable: 1001 kB\n"),None);
        assert_eq!(memoria_disponible("MemTotal: 1000 kB\nMemAvailable: 500 kB\nMemAvailable: 1 kB\n"),None);
        assert_eq!(memoria_disponible("MemAvailable: 500 kB\n"),None);
        assert_eq!(eventos_sin_oom("low 0\noom 0\noom_kill 0\n"),Some(true));
        assert_eq!(eventos_sin_oom("oom 1\noom_kill 0\n"),Some(false));
        assert_eq!(eventos_sin_oom("oom 0\noom 1\noom_kill 0\n"),None);
        assert_eq!(eventos_sin_oom("oom 0\n"),None);
        assert_eq!(eventos_sin_oom("oom 0\noom_kill invalido\n"),None);
        assert_eq!(eventos_sin_oom("oom 0\noom_kill 0\nmax\n"),None);
        assert_eq!(presion_memoria("some avg10=1.00 total=1\nfull avg10=5.00 total=2\n"),Some(5.0));
        assert_eq!(presion_memoria("full avg10=0.00\nfull avg10=9.00\n"),None);
        assert_eq!(presion_memoria("full avg10=0.00 avg10=9.00 total=2\n"),None);
        assert_eq!(presion_memoria("full avg10=0.00 total=2 total=3\n"),None);
        assert_eq!(presion_memoria("full avg10=NaN\n"),None);
    }
}
