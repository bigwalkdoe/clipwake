pub fn is_denied(source_app: &str, window_title: &str, excluded_apps: &[String]) -> bool {
    let source = source_app.to_lowercase();
    let title = window_title.to_lowercase();
    excluded_apps.iter().any(|app| {
        let needle = app.to_lowercase();
        !needle.is_empty() && (source.contains(&needle) || title.contains(&needle))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_app_id_case_insensitively() {
        let apps = vec!["com.1password.1Password".to_string()];
        assert!(is_denied("com.1password.1password", "Vault", &apps));
    }
}
