//! Transporte de las consultas y persistencia SQLite exclusiva del catálogo público.
use super::{
    interfaces::Repository,
    models::{Spec, Table},
};
use crate::infrastructure::http::ApiBase;
use reqwest::{Url, header::HeaderValue};
use rusqlite::{Connection, OptionalExtension, params};
use serde_json::Value;
use std::path::PathBuf;

/// Agrupa la base de API, la sesión y el acceso al portal durante una operación.
pub struct DesktopRepository {
    pub api: ApiBase,
    pub portal: Option<super::portal::Portal>,
    pub session: Option<HeaderValue>,
    pub database: PathBuf,
}
impl DesktopRepository {
    /// Abre el archivo local y prepara la tabla del catálogo público.
    fn db(&self) -> Result<Connection, &'static str> {
        std::fs::create_dir_all(self.database.parent().ok_or("STORAGE")?).map_err(|_| "STORAGE")?;
        let db = Connection::open(&self.database).map_err(|_| "STORAGE")?;
        match db
            .pragma_query_value(None, "user_version", |row| row.get::<_, i32>(0))
            .map_err(|_| "STORAGE")?
        {
            0 => db
                .execute_batch(include_str!("../../../migrations/001_public_catalog.sql"))
                .map_err(|_| "STORAGE")?,
            1 => (),
            _ => return Err("STORAGE"),
        }
        Ok(db)
    }
    /// Separa las copias según su origen para que un cambio de ambiente no mezcle catálogos.
    fn cache_key(&self) -> Result<String, &'static str> {
        Ok(format!(
            "anonymous:{}",
            self.api.endpoint(&["productos", "catalogo"])?
        ))
    }
    /// Selecciona la cookie que corresponde enviar según la ruta.
    fn request_session(&self, route: &str) -> Option<HeaderValue> {
        // La copia pública y las exportaciones deben excluir precios personalizados.
        if route == "productos/catalogo" {
            None
        } else {
            self.session.clone()
        }
    }
    /// Construye el destino utilizado para validar las cookies de acceso.
    pub fn session_url(&self) -> Result<Url, &'static str> {
        // ApiBase ya restringe el destino a la API o al proxy configurados.
        self.api.endpoint(&["registro", "sesion", "actual"])
    }
}
impl Repository for DesktopRepository {
    /// Añade paginación si procede. DIAN utiliza limite y los demás endpoints usan limit.
    async fn get(&self, spec: &Spec, page: Option<u16>) -> Result<Value, &'static str> {
        let mut url = self
            .api
            .endpoint(&spec.route.split('/').collect::<Vec<_>>())?;
        if self.session.is_some() {
            self.session_url()?;
        }
        if let Some(number) = page {
            let limit = if spec.route == "dian/trazabilidad/facturas" {
                "limite"
            } else {
                "limit"
            };
            url.query_pairs_mut()
                .append_pair("page", &number.to_string())
                .append_pair(limit, "50");
        }
        if let Some(portal) = &self.portal {
            if spec.route != "productos/catalogo" {
                return portal.get(&url).await;
            }
        }
        self.api
            .read_request(url, self.request_session(spec.route))
            .await
    }
    /// Codifica la ruta como un parámetro de consulta y conserva el transporte de sesión actual.
    async fn actions(&self, path: &str) -> Result<Value, &'static str> {
        self.session_url()?;
        let mut url = self.api.endpoint(&["seguridad", "rutas", "mis-acciones"])?;
        url.query_pairs_mut().append_pair("paths", path);
        if let Some(portal) = &self.portal {
            return portal.get(&url).await;
        }
        let auth = self.session.as_ref().ok_or("SESSION")?;
        self.api.read_request(url, Some(auth.clone())).await
    }
    /// Guarda la tabla serializada bajo la clave pública del origen.
    fn store(&self, table: &Table) -> Result<(), &'static str> {
        let mut db = self.db()?;
        let tx = db.transaction().map_err(|_| "STORAGE")?;
        let json = serde_json::to_string(table).map_err(|_| "STORAGE")?;
        tx.execute("INSERT INTO public_catalog(source,payload) VALUES (?1,?2) ON CONFLICT(source) DO UPDATE SET payload=excluded.payload",params![self.cache_key()?,json]).map_err(|_|"STORAGE")?;
        tx.commit().map_err(|_| "STORAGE")
    }
    /// Deserializa la copia y la marca como local para advertir sobre su antigüedad.
    fn cached(&self) -> Result<Table, &'static str> {
        let raw: String = self
            .db()?
            .query_row(
                "SELECT payload FROM public_catalog WHERE source=?1",
                [self.cache_key()?],
                |row| row.get(0),
            )
            .optional()
            .map_err(|_| "STORAGE")?
            .ok_or("EMPTY")?;
        let mut table: Table = serde_json::from_str(&raw).map_err(|_| "STORAGE")?;
        table.cached = true;
        Ok(table)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn catalog_is_anonymous_after_access_checks() {
        let repo = DesktopRepository {
            portal: None,
            database: PathBuf::new(),
            session: Some(HeaderValue::from_static("fixture")),
            api: ApiBase::cloud().unwrap(),
        };
        assert!(repo.request_session("productos/catalogo").is_none());
        assert!(repo.request_session("registro/sesion/actual").is_some());
        assert!(repo.request_session("seguridad/rutas/mi-sidebar").is_some());
        assert!(repo.cache_key().unwrap().starts_with("anonymous:"));
    }
    #[test]
    fn sqlite_round_trip_and_source_isolation() {
        let root = std::env::temp_dir().join(format!(
            "mabs-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let mut repo = DesktopRepository {
            portal: None,
            database: root.join("test.db"),
            session: None,
            api: ApiBase::cloud().unwrap(),
        };
        assert!(repo.cached().is_err());
        repo.store(&Table {
            columns: vec!["SKU".into()],
            rows: vec![vec!["A".into()]],
            timestamp: 1,
            cached: false,
            truncated: false,
            more: false,
        })
        .unwrap();
        let t = repo.cached().unwrap();
        assert!(t.cached);
        assert_eq!(t.rows[0][0], "A");
        repo.api = ApiBase::qa_proxy().unwrap();
        assert!(repo.cached().is_err());
        assert!(repo.session_url().is_ok());
        std::fs::remove_file(&repo.database).unwrap();
        std::fs::remove_dir(root).unwrap();
    }
}
