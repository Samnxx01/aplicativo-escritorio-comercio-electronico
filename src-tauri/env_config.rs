//! Validador común a build.rs y las pruebas. Los errores identifican la variable sin revelar su contenido.
use std::collections::BTreeMap;

/// Acepta una etiqueta DNS en minúsculas de hasta 63 caracteres, sin guiones en los extremos.
fn valid_label(label: &str) -> bool {
    (1..=63).contains(&label.len())
        && !label.starts_with('-')
        && !label.ends_with('-')
        && label
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// Valida el dominio base y reserva espacio para el punto y al menos un carácter de subdominio.
fn valid_domain(domain: &str) -> bool {
    domain.contains('.')
        && domain.len() <= 251
        && domain.split('.').all(valid_label)
        && domain
            .rsplit('.')
            .next()
            .is_some_and(|tld| tld.bytes().all(|b| b.is_ascii_lowercase()))
}

/// Exige HTTPS y exactamente un subdominio bajo el dominio configurado. La comparación exacta excluye puertos, rutas y credenciales.
fn valid_origin(value: &str, domain: &str) -> bool {
    let Some(host) = value.strip_prefix("https://") else {
        return false;
    };
    host.len() <= 253
        && host
            .split_once('.')
            .is_some_and(|(label, suffix)| valid_label(label) && suffix == domain)
}

/// Convierte las líneas CLAVE=valor en referencias al texto de entrada.
/// Rechaza claves desconocidas, duplicadas o ausentes. El proxy debe compartir origen con el portal porque reutiliza su sesión.
pub fn parse(source: &str) -> Result<BTreeMap<&str, &str>, &'static str> {
    let mut entries = BTreeMap::new();
    for line in source.trim_start_matches('\u{feff}').lines().map(str::trim) {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (key, value) = line.split_once('=').ok_or("Se esperaba VARIABLE=valor")?;
        let (key, value) = (key.trim(), value.trim());
        if !matches!(
            key,
            "TRUSTED_DOMAIN" | "API_BASE_URL" | "FRONTEND_URL" | "API_PROXY_URL"
        ) {
            return Err("Solo se admiten el dominio y las tres URL públicas");
        }
        if entries.insert(key, value).is_some() {
            return Err("Variable repetida");
        }
    }
    if entries.len() != 4 {
        return Err("Falta una variable obligatoria");
    }
    let domain = entries["TRUSTED_DOMAIN"];
    if !valid_domain(domain) {
        return Err("TRUSTED_DOMAIN inválido");
    }
    let frontend = entries["FRONTEND_URL"];
    if !valid_origin(frontend, domain) {
        return Err("FRONTEND_URL inválida");
    }
    if !entries["API_BASE_URL"]
        .strip_suffix("/api")
        .is_some_and(|origin| valid_origin(origin, domain))
    {
        return Err("API_BASE_URL inválida");
    }
    if entries["API_PROXY_URL"].strip_suffix("/api") != Some(frontend) {
        return Err("API_PROXY_URL debe ser FRONTEND_URL seguida de /api");
    }
    Ok(entries)
}

#[test]
fn accepts_public_settings_only() {
    let file = include_str!("../.env");
    assert!(parse(file).is_ok());
    for extra in ["TOKEN=private", "API_BASE_URL=duplicate", "invalid"] {
        assert!(parse(&format!("{file}\n{extra}")).is_err());
    }
    assert!(parse("").is_err());
    let settings = parse(file).unwrap();
    let frontend = settings["FRONTEND_URL"];
    let other = frontend.replacen("https://", "https://other-", 1);
    assert!(parse(&file.replace(settings["API_PROXY_URL"], &format!("{other}/api"))).is_err());
}

#[test]
fn rejects_untrusted_origins() {
    let settings = parse(include_str!("../.env")).unwrap();
    let frontend = settings["FRONTEND_URL"];
    let domain = settings["TRUSTED_DOMAIN"];
    for origin in [
        frontend.replacen("https://", "http://", 1),
        format!("{frontend}.evil.test"),
        frontend.replacen("https://", "https://user@", 1),
        format!("{frontend}:8080"),
        format!("{frontend}/other"),
        format!("{frontend}?token=x"),
        format!("{frontend}#fragment"),
    ] {
        assert!(!valid_origin(&origin, domain));
    }
}

#[test]
fn changing_the_configured_domain_updates_both_origins() {
    let file = include_str!("../.env");
    let domain = parse(file).unwrap()["TRUSTED_DOMAIN"];
    assert!(parse(&file.replace(domain, "example.test")).is_ok());
    assert!(
        parse(&file.replacen(
            &format!("TRUSTED_DOMAIN={domain}"),
            "TRUSTED_DOMAIN=unrelated.invalid",
            1
        ))
        .is_err()
    );
    for invalid in [
        "",
        "test",
        "a..test",
        "a.test:443",
        "a.test/path",
        "127.0.0.1",
        "*.test",
    ] {
        assert!(!valid_domain(invalid));
    }
}
