//! `api-schema.json` is what the UI's API client is generated from, and what
//! the dev server and nginx route on, so it has to match the registered routes.

use std::path::Path;

#[test]
fn api_schema_is_up_to_date() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("api-schema.json");
    let expected = format!("{}\n", recipeyak::openapi().to_pretty_json().unwrap());
    if std::env::var_os("UPDATE_SCHEMA").is_some() {
        std::fs::write(&path, &expected).unwrap();
        return;
    }
    let actual = std::fs::read_to_string(&path).unwrap_or_default();
    assert!(
        actual == expected,
        "api-schema.json is out of date, regenerate it with `./s/generate-schema`"
    );
}

/// utoipa names each schema after its type, and a second type with the same
/// name silently replaces the first in the schema, so the UI's client gets
/// the wrong shape. Rename one, or give it `#[schema(as = ...)]`.
#[test]
fn schema_type_names_are_unique() {
    let derive = regex::Regex::new(
        r"#\[derive\([^)]*\bToSchema\b[^)]*\)\]\s*(?:#\[[^\]]*\]\s*|///[^\n]*\s*)*(?:pub(?:\([^)]*\))? )?(?:struct|enum) (\w+)",
    )
    .unwrap();
    let mut seen = std::collections::HashMap::<String, std::path::PathBuf>::new();
    let mut duplicates = Vec::new();
    let mut dirs = vec![Path::new(env!("CARGO_MANIFEST_DIR")).join("src")];
    while let Some(dir) = dirs.pop() {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                dirs.push(path);
                continue;
            }
            let source = std::fs::read_to_string(&path).unwrap();
            for name in derive.captures_iter(&source).map(|c| c[1].to_string()) {
                if let Some(first) = seen.insert(name.clone(), path.clone()) {
                    duplicates.push(format!(
                        "{name}: {} and {}",
                        first.display(),
                        path.display()
                    ));
                }
            }
        }
    }
    assert!(
        duplicates.is_empty(),
        "duplicate schema names: {duplicates:#?}"
    );
}
