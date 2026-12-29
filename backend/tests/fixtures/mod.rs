#![allow(dead_code)]

use std::path::{Path, PathBuf};

use axum::{
    Router,
    body::{Body, to_bytes},
    http::{HeaderMap, Request, StatusCode, header},
};
use serde_json::{Value, json};
use sircle::{app::{estado::Estado, router::router}, modules::escenarios::importacion};
use tower::ServiceExt;

pub struct Servidor {
    _directorio: tempfile::TempDir,
    pub db: PathBuf,
    pub app: Router,
}

/// Preparar una copia temporal representativa de v30 para ensayar ascenso.
pub fn proyectar_trabajos_v30(db: &rusqlite::Connection) {
    db.execute_batch(
        "DROP TABLE IF EXISTS ciclos_evaluacion;
         DROP INDEX IF EXISTS ejecuciones_por_entrega;
         DROP INDEX IF EXISTS evaluacion_plazos;
         DROP INDEX IF EXISTS evaluacion_abiertas_fifo;
         DROP INDEX IF EXISTS evaluacion_secuencia;"
    ).unwrap();
    let version: i64 = db.pragma_query_value(None,"user_version",|r|r.get(0)).unwrap();
    if version>=31 {
        for columna in ["aviso_tardio_ms","inicio_ciclo_ms","ciclo","secuencia","llegada_verificada","llegada_ms","manual","intentos"] {
            db.execute_batch(&format!("ALTER TABLE trabajos_evaluacion DROP COLUMN {columna};")).unwrap();
        }
    }
    db.pragma_update(None,"user_version",30).unwrap();
}

impl Servidor {
    pub fn nuevo() -> Self {
        let directorio = tempfile::tempdir().unwrap();
        let db = directorio.path().join("prueba.sqlite");
        let datos = Path::new(env!("CARGO_MANIFEST_DIR")).join("../dataset");
        importacion::preparar(&db, &datos).unwrap();
        let app = router(Estado::con_base(db.clone()).unwrap());
        Self { _directorio: directorio, db, app }
    }

    pub fn copiar(base: &Path) -> Self {
        let directorio = tempfile::tempdir().unwrap();
        let db = directorio.path().join("prueba.sqlite");
        sircle::sqlite::respaldar(base, &db).unwrap();
        sircle::sqlite::migrar(&mut sircle::sqlite::abrir_existente(&db).unwrap()).unwrap();
        let app = router(Estado::con_base(db.clone()).unwrap());
        Self { _directorio: directorio, db, app }
    }

    pub async fn consultar(
        &self, metodo: &str, ruta: &str, cookie: Option<&str>, cuerpo: Option<Value>,
    ) -> Respuesta {
        self.peticion(metodo, ruta, cookie, None, cuerpo).await
    }

    pub async fn peticion(
        &self, metodo: &str, ruta: &str, cookie: Option<&str>, clave: Option<&str>, cuerpo: Option<Value>,
    ) -> Respuesta {
        self.peticion_con_revision(metodo, ruta, cookie, clave, None, cuerpo).await
    }

    pub async fn peticion_con_revision(
        &self, metodo: &str, ruta: &str, cookie: Option<&str>, clave: Option<&str>,
        revision: Option<i64>, cuerpo: Option<Value>,
    ) -> Respuesta {
        let mut peticion = Request::builder().method(metodo).uri(ruta);
        if let Some(cookie) = cookie {
            peticion = peticion.header(header::COOKIE, cookie);
        }
        if let Some(clave) = clave {
            peticion = peticion.header("idempotency-key", clave);
        }
        if let Some(revision) = revision {
            peticion = peticion.header("x-revision-esperada", revision.to_string());
        }
        let cuerpo = match cuerpo {
            Some(cuerpo) => {
                peticion = peticion.header(header::CONTENT_TYPE, "application/json");
                Body::from(cuerpo.to_string())
            }
            None => Body::empty(),
        };
        let res = self.app.clone().oneshot(peticion.body(cuerpo).unwrap()).await.unwrap();
        let (partes, cuerpo) = res.into_parts();
        let bytes = to_bytes(cuerpo, 1024 * 1024).await.unwrap();
        let cuerpo = if bytes.is_empty() {
            Value::Null
        } else if partes.headers.get(header::CONTENT_TYPE).is_some_and(|tipo| tipo.as_bytes().starts_with(b"text/plain")) {
            Value::String(String::from_utf8(bytes.to_vec()).unwrap())
        } else {
            serde_json::from_slice(&bytes).unwrap()
        };
        Respuesta { estado: partes.status, cabeceras: partes.headers, cuerpo }
    }

    pub async fn entrar(&self, identidad: &str) -> (String, Respuesta) {
        let sesion = self.consultar("POST", "/api/sesiones", None, Some(json!({"identidad": identidad}))).await;
        assert_eq!(sesion.estado, StatusCode::CREATED);
        let cookie = sesion.cabeceras[header::SET_COOKIE].to_str().unwrap();
        assert!(cookie.contains("HttpOnly") && cookie.contains("SameSite=Strict"));
        (cookie.split(';').next().unwrap().to_owned(), sesion)
    }
}

pub struct Respuesta {
    pub estado: StatusCode,
    pub cabeceras: HeaderMap,
    pub cuerpo: Value,
}
pub mod intento_lr;
pub mod versiones_rubrica;
