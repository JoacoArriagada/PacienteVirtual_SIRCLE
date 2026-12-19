use axum::{
    Json,
    http::{HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use serde_json::json;

#[derive(Debug)]
pub struct ErrorApi {
    pub estado: StatusCode,
    pub mensaje: &'static str,
    pub codigo: Option<&'static str>,
    reintento: Option<(bool,u32)>,
}

impl ErrorApi {
    pub fn nuevo(estado: StatusCode, mensaje: &'static str) -> Self {
        Self { estado, mensaje, codigo: None, reintento:None }
    }

    pub fn con_codigo(mut self, codigo: &'static str) -> Self {
        self.codigo = Some(codigo);
        self
    }

    pub fn con_reintento(mut self, permitido: bool, espera_segundos: u32) -> Self {
        self.reintento = Some((permitido,espera_segundos));
        self
    }

    pub fn interno(error: impl std::fmt::Display) -> Self {
        eprintln!("Fallo interno de la API: {error}");
        Self::nuevo(StatusCode::INTERNAL_SERVER_ERROR, "No se pudo completar la operación.")
    }
}

impl From<rusqlite::Error> for ErrorApi {
    fn from(error: rusqlite::Error) -> Self {
        if matches!(&error, rusqlite::Error::SqliteFailure(causa, _) if causa.code == rusqlite::ErrorCode::CannotOpen) {
            Self::nuevo(StatusCode::SERVICE_UNAVAILABLE, "La base no está disponible. Reintenta cuando se restaure.")
                .con_codigo("base_no_disponible")
                .con_reintento(false, 1)
        } else {
            Self::interno(error)
        }
    }
}

impl IntoResponse for ErrorApi {
    fn into_response(self) -> Response {
        let mut cuerpo = json!({ "mensaje": self.mensaje });
        if let Some(codigo) = self.codigo {
            cuerpo["codigo"] = json!(codigo);
        }
        if let Some((permitido,espera)) = self.reintento {
            cuerpo["reintentable"] = json!(permitido);
            return (self.estado,[(header::RETRY_AFTER,HeaderValue::from(espera))],Json(cuerpo)).into_response();
        }
        (self.estado, Json(cuerpo)).into_response()
    }
}
