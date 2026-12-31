//! Pruebas con repositorios simulados. Cubren aislamiento de datos, permisos, paginación y revocación.
use super::*;
use serde_json::json;

#[test]
fn project_only_listed_product_fields() {
    let table = project(
        Module::Products,
        &json!({"ok":true,"data":[{"nombre":"B","precioFinal":0,"token":"NO","cliente":"NO"}]}),
    )
    .unwrap();
    assert_eq!(table.rows[0][3], "0");
    assert!(!serde_json::to_string(&table).unwrap().contains("NO"));
}
#[test]
fn no_private_data_without_active_scope() {
    for body in [
        json!({}),
        json!({"ok":true,"usuario":{"rolInfo":{"fuente":"roles"},"id":"u","estado":true}}),
        json!({"ok":true,"usuario":{"rolInfo":{"fuente":"roles"},"id":"u","estado":true,"tenantGlobalId":"t"},"sesion":{"herenciaTenantCancelada":true}}),
    ] {
        assert!(validate_session(&body).is_err())
    }
}
#[test]
fn nested_values_and_empty_results() {
    let t = project(
        Module::Cash,
        &json!({"ok":true,"data":[{"cierre":{"diferencia":-4}}]}),
    )
    .unwrap();
    assert_eq!(t.rows[0][4], "-4");
    assert!(
        project(Module::Sales, &json!({"ok":true,"data":[]}))
            .unwrap()
            .rows
            .is_empty()
    );
    assert!(project(Module::Dian, &json!({"ok":false,"data":[]})).is_err());
}
#[test]
fn all_modules_have_distinct_read_contracts() {
    use Module::*;
    let routes = [
        Products, Users, Inventory, Kardex, Warehouses, Purchases, Sales, Pos, Cash, Clients,
        Suppliers, Accounting, Dian, Reports,
    ]
    .map(|m| spec(m).route);
    assert_eq!(
        routes
            .into_iter()
            .collect::<std::collections::HashSet<_>>()
            .len(),
        14
    );
    assert!(serde_json::from_str::<Module>("\"../admin\"").is_err());
}

#[test]
fn pagination_envelopes() {
    let t = project(
        Module::Sales,
        &json!({"ok":true,"data":{"filas":[{"total":2500}],"total":67,"page":1,"limit":50}}),
    )
    .unwrap();
    assert!(t.more);
    assert_eq!(t.rows[0][4], "2500");
    assert!(has_more(&json!({"hayMas":true})));
    assert!(!has_more(&json!({"page":2,"limit":50,"total":100})));
}
#[test]
fn private_modules_project_only_safe_fields() {
    use Module::*;
    for (module, record) in [
        (Inventory, json!({"sku":"X"})),
        (Kardex, json!({"cantidad":3})),
        (Warehouses, json!({"nombre":"A"})),
        (Purchases, json!({"numeroOrden":"1"})),
        (Sales, json!({"total":1})),
        (Pos, json!({"codigo":"A"})),
        (Cash, json!({"cierre":{"diferencia":0}})),
        (Clients, json!({"nombreCompleto":"A"})),
        (Suppliers, json!({"nombre":"A"})),
        (Accounting, json!({"razonSocial":"A"})),
        (Dian, json!({"invoiceNumber":"AA1"})),
        (Reports, json!({"stockMinimo":1})),
    ] {
        let mut row = record;
        row["token"] = json!("SECRET");
        let table = project(module, &json!({"ok":true,"data":[row]})).unwrap();
        assert!(!serde_json::to_string(&table).unwrap().contains("SECRET"));
        assert_eq!(table.rows.len(), 1);
    }
    let menu = project(
        Users,
        &json!({"success":true,"menu":[{"name":"Raíz","children":[{"path":"/a"}]}]}),
    )
    .unwrap();
    assert_eq!(menu.rows.len(), 2);
}

/// Simula una sesión activa o caducada y detecta accesos imprevistos al almacenamiento.
struct SessionFixture(bool);
impl Repository for SessionFixture {
    async fn actions(&self, path: &str) -> Result<Value, &'static str> {
        Ok(
            json!({"success":true,"data":{"paths":[path],"sinVistaRegistrada":false,"metodos":["GET"]}}),
        )
    }
    async fn get(&self, requested: &Spec, page: Option<u16>) -> Result<Value, &'static str> {
        if requested.route == SESSION.route {
            if !self.0 {
                return Err("SESSION");
            }
            return Ok(
                json!({"ok":true,"usuario":{"rolInfo":{"fuente":"roles"},"id":"u","tenantGlobalId":"t","estado":true},"sesion":{"herenciaTenantCancelada":false}}),
            );
        }
        assert!(self.0);
        if requested.route == "seguridad/rutas/mi-sidebar" {
            return Ok(
                json!({"success":true,"menu":[{"name":"Ventas","component":"DashboardVenta.tsx","path":"/admin/ventas"}]}),
            );
        }
        assert_eq!(requested.route, "pos/ventas");
        assert_eq!(page, Some(2));
        Ok(json!({"ok":true,"data":{"filas":[{"total":9}],"page":2,"limit":50,"total":51}}))
    }
    fn store(&self, _: &Table) -> Result<(), &'static str> {
        panic!("Una consulta privada no debe escribir SQLite")
    }
    fn cached(&self) -> Result<Table, &'static str> {
        panic!("Una consulta privada no debe leer SQLite")
    }
}
#[test]
fn private_access_requires_session_and_never_uses_cache() {
    tauri::async_runtime::block_on(async {
        assert_eq!(
            query(&SessionFixture(false), Module::Sales, false, 1)
                .await
                .unwrap_err(),
            "SESSION"
        );
        assert_eq!(
            query(&SessionFixture(true), Module::Sales, true, 1)
                .await
                .unwrap_err(),
            "DENIED"
        );
        let table = query(&SessionFixture(true), Module::Sales, false, 2)
            .await
            .unwrap();
        assert!(!table.more);
        assert_eq!(table.rows[0][4], "9");
    })
}
#[test]
fn products_require_login_even_for_local_copy() {
    tauri::async_runtime::block_on(async {
        for offline in [true, false] {
            assert_eq!(
                query(&SessionFixture(false), Module::Products, offline, 1)
                    .await
                    .unwrap_err(),
                "SESSION"
            );
        }
    });
}
#[test]
fn local_copy_checks_session_and_menu() {
    struct Offline;
    impl Repository for Offline {
        async fn actions(&self, path: &str) -> Result<Value, &'static str> {
            Ok(
                json!({"success":true,"data":{"paths":[path],"sinVistaRegistrada":false,"metodos":["GET"]}}),
            )
        }
        async fn get(&self, spec: &Spec, _: Option<u16>) -> Result<Value, &'static str> {
            if spec.route == "seguridad/rutas/mi-sidebar" {
                return Ok(
                    json!({"success":true,"menu":[{"name":"Productos","component":"GestionProductos","path":"/admin/productos"}]}),
                );
            }
            assert_eq!(spec.route, SESSION.route);
            SessionFixture(true).get(spec, None).await
        }
        fn store(&self, _: &Table) -> Result<(), &'static str> {
            panic!("No se debe sobrescribir la copia")
        }
        fn cached(&self) -> Result<Table, &'static str> {
            Err("EMPTY")
        }
    }
    tauri::async_runtime::block_on(async {
        assert_eq!(
            query(&Offline, Module::Products, true, 1)
                .await
                .unwrap_err(),
            "EMPTY"
        );
    })
}

#[test]
fn native_reads_use_resource_permissions_and_keep_cache_protected() {
    struct Native(bool);
    impl Repository for Native {
        async fn actions(&self, _: &str) -> Result<Value, &'static str> {
            Ok(json!({"success":false}))
        }
        async fn get(&self, request: &Spec, page: Option<u16>) -> Result<Value, &'static str> {
            if request.route == SESSION.route {
                return SessionFixture(true).get(request, None).await;
            }
            if request.route == "seguridad/rutas/mi-sidebar" {
                let component = if self.0 { "Inventario" } else { "Dashboard" };
                return Ok(
                    json!({"success":true,"menu":[{"component":component,"path":"/admin/test","name":"Test"}]}),
                );
            }
            assert!(!self.0, "Missing GET must prevent the request");
            assert_eq!(page, Some(1));
            match request.route {
                "inventario/kardex" => Ok(json!({"ok":true,"data":[{"cantidad":3}]})),
                "pos/ventas" => Err("DENIED"),
                _ => panic!("unexpected endpoint"),
            }
        }
        fn store(&self, _: &Table) -> Result<(), &'static str> {
            panic!()
        }
        fn cached(&self) -> Result<Table, &'static str> {
            panic!()
        }
    }
    tauri::async_runtime::block_on(async {
        assert_eq!(
            query(&Native(false), Module::Kardex, false, 1)
                .await
                .unwrap()
                .rows[0][4],
            "3"
        );
        assert_eq!(
            query(&Native(false), Module::Sales, false, 1)
                .await
                .unwrap_err(),
            "DENIED"
        );
        assert_eq!(
            query(&Native(true), Module::Kardex, false, 1)
                .await
                .unwrap_err(),
            "DENIED"
        );
        assert_eq!(
            query(&SessionFixture(true), Module::Products, true, 1)
                .await
                .unwrap_err(),
            "DENIED"
        );
    })
}

#[test]
fn every_module_rechecks_access_after_menu_revocation() {
    use Module::*;
    struct Actor {
        component: &'static str,
        revoked: std::cell::Cell<bool>,
    }
    impl Repository for Actor {
        async fn actions(&self, path: &str) -> Result<Value, &'static str> {
            Ok(
                json!({"success":true,"data":{"paths":[path],"sinVistaRegistrada":false,"metodos":["GET"]}}),
            )
        }
        async fn get(&self, request: &Spec, _: Option<u16>) -> Result<Value, &'static str> {
            if request.route == SESSION.route {
                return SessionFixture(true).get(request, None).await;
            }
            if request.route == "seguridad/rutas/mi-sidebar" {
                if self.revoked.get() {
                    return Ok(json!({"success":true,"menu":[]}));
                }
                return Ok(json!({"success":true,"menu":[{
                    "name":"Formulario","component":self.component,"path":"/admin/formulario"
                }]}));
            }
            assert!(!self.revoked.get());
            Ok(json!({"ok":true,"data":[]}))
        }
        fn store(&self, _: &Table) -> Result<(), &'static str> {
            assert!(!self.revoked.get());
            Ok(())
        }
        fn cached(&self) -> Result<Table, &'static str> {
            panic!("El flujo de consulta en línea no debe leer la copia")
        }
    }
    tauri::async_runtime::block_on(async {
        for (module, component) in [
            (Products, "GestionProductos"),
            (Users, "GestionUsuarios"),
            (Inventory, "Inventario"),
            (Kardex, "InventarioMovimientosPage"),
            (Warehouses, "InventarioBodegasPage"),
            (Purchases, "InventarioOrdenComprasPage"),
            (Sales, "DashboardVenta"),
            (Pos, "PosMostrador"),
            (Cash, "ParametrizacionCajas"),
            (Clients, "TercerosCrudModalPage"),
            (Suppliers, "Proveedores"),
            (Accounting, "ParametrizacionContable"),
            (Dian, "DianConsulta"),
            (Reports, "Inventario"),
        ] {
            let actor = Actor {
                component,
                revoked: std::cell::Cell::new(false),
            };
            query(&actor, module, false, 1).await.unwrap();
            actor.revoked.set(true);
            assert_eq!(query(&actor, module, false, 1).await.unwrap_err(), "DENIED");
        }
    })
}

#[test]
fn only_administrative_role_sources_are_admitted() {
    let mut body =
        json!({"ok":true,"usuario":{"id":"u","estado":true,"tenantGlobalId":"t","rol":"ADMIN"}});
    assert_eq!(validate_session(&body), Err("DENIED"));
    for source in ["rolesCorporativos", "rolescorporativos", "desconocido", ""] {
        body["usuario"]["rolInfo"]["fuente"] = json!(source);
        assert_eq!(validate_session(&body), Err("DENIED"));
    }
    for source in ["roles", "rolesGlobales", "ROLESGLOBALES"] {
        body["usuario"]["rolInfo"]["fuente"] = json!(source);
        assert!(validate_session(&body).is_ok());
    }
    body["usuario"]["auth"]["tenantScope"]["rol"]["fuente"] = json!("rolesCorporativos");
    assert_eq!(validate_session(&body), Err("DENIED"));
    body["usuario"]["rolInfo"] = json!(null);
    body["usuario"]["auth"]["tenantScope"]["rol"]["fuente"] = json!("roles");
    assert!(validate_session(&body).is_ok());
    body["usuario"]["rolCorporativoScope"] = json!({"id":"corporativo"});
    assert_eq!(validate_session(&body), Err("DENIED"));
}
