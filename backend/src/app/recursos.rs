use std::{fs::File, io::{self, Read}, path::Path, time::{Duration, Instant}};

const MIB: u64 = 1024 * 1024;
const MAX_LECTURA: u64 = 65_536;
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
            cuota_motor:7168*MIB,energia:true,sin_intercambio_ni_oom:true }
    }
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
    if !cgroup(&leer("/proc/self/mountinfo")?, Path::new(GRUPO_PROPIO), 256 * MIB, false)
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

pub(crate) fn adquirir(cuota_motor_mib: u64, red_requerida: bool, frontend_id: &str, motor_id: &str) -> Option<Muestra> {
    let adquirida=Instant::now();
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
    let backend=cgroup(&mounts,Path::new(GRUPO_PROPIO),512*MIB,false)?;
    let frontend_ruta = ruta.join("frontend");
    let motor_ruta = ruta.join("inferencia");
    if !grupo_de_instancia(&mounts, &frontend_ruta, frontend_id)
        || !grupo_de_instancia(&mounts, &motor_ruta, motor_id) {
        return None;
    }
    let frontend=cgroup(&mounts,&frontend_ruta,256*MIB,true)?;
    let motor=cgroup(&mounts,&motor_ruta,cuota_motor,true)?;
    Some(Muestra { adquirida,disponible,temperatura,psi,memoria_motor:motor.0,cuota_motor,energia,
        sin_intercambio_ni_oom:backend.1 && frontend.1 && motor.1 })
}

pub(crate) fn id_instancia(id: &str) -> bool {
    id.len() == 12 && id.bytes().all(|c| c.is_ascii_hexdigit())
}

fn grupo_de_instancia(mounts: &str, destino: &Path, instancia: &str) -> bool {
    id_instancia(instancia)
        && origen(mounts, &destino.join("memory.max"), "cgroup2", "memory.max")
            .and_then(Path::parent).and_then(Path::file_name).and_then(|s| s.to_str())
            .is_some_and(|nombre| {
                let id = nombre.strip_prefix("docker-").and_then(|s| s.strip_suffix(".scope")).unwrap_or(nombre);
                id.len() == 64 && id.starts_with(instancia) && id.bytes().all(|b| b.is_ascii_hexdigit())
            })
}

fn cgroup(mounts:&str,ruta:&Path,cuota:u64,ligado:bool) -> Option<(u64,bool)> {
    let raiz=if ligado {
        let archivo=ruta.join("memory.max");
        origen(mounts,&archivo,"cgroup2","memory.max")?.parent()
    } else {
        origen(mounts,ruta,"cgroup2","")?;
        None
    };
    let leer_campo=|nombre| {
        let archivo=ruta.join(nombre);
        if ligado && origen(mounts,&archivo,"cgroup2",nombre)?.parent()!=raiz {
            return None;
        }
        leer(archivo).ok()
    };
    let limite=leer_campo("memory.max")?;
    let swap_max=leer_campo("memory.swap.max")?;
    let swap=leer_campo("memory.swap.current")?;
    let uso=leer_campo("memory.current")?;
    if entero(limite.trim())?!=cuota || entero(swap_max.trim())?!=0 { return None; }
    let eventos=leer_campo("memory.events")?;
    let estable=entero(swap.trim())?==0 && eventos_sin_oom(&eventos)?;
    Some((entero(uso.trim())?,estable))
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
        (destino==ruta && (archivo.is_empty() || raiz.file_name()?.to_str()?==archivo)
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
    fn acepta_solo_el_seudoarchivo_con_montaje_de_solo_lectura() {
        let ruta=Path::new("/run/sircle/recursos/temperatura");
        let valido="41 40 0:23 /devices/virtual/thermal/thermal_zone0/temp /run/sircle/recursos/temperatura ro,nosuid - sysfs sysfs rw";
        assert!(origen(valido,ruta,"sysfs","temp").is_some());
        assert!(origen(valido,ruta,"cgroup2","temp").is_none());
        assert!(origen(&valido.replace(" ro,"," rw,"),ruta,"sysfs","temp").is_none());
        assert!(origen(valido,ruta,"sysfs","capacity").is_none());
    }

    #[test]
    fn preflight_rechaza_contadores_de_otra_instancia_y_margen_insuficiente() {
        let id = "0123456789ab";
        let destino = Path::new("/run/sircle/recursos/inferencia");
        let mounts = format!(
            "41 40 0:23 /system.slice/docker-{id}{}.scope/memory.max {}/memory.max ro - cgroup2 cgroup rw",
            "0".repeat(52), destino.display(),
        );
        assert!(grupo_de_instancia(&mounts, destino, id));
        assert!(!grupo_de_instancia(&mounts, destino, "1123456789ab"));
        assert!(!Muestra::sana(Instant::now()).permite_preparar(false));
        let apta = Muestra { disponible: 10240 * MIB, ..Muestra::sana(Instant::now()) };
        assert!(apta.permite_preparar(false));
        assert!(!Muestra { disponible: apta.disponible - 1, ..apta }.permite_preparar(false));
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

        // El perfil superior requiere su propia cuota más 1 GiB para el resto
        // de servicios y 2 GiB libres; no hereda el umbral del perfil de 8 GiB.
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
