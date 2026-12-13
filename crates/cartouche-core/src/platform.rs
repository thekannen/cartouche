//! Which systems a mod runs on: the optional `platforms` field of `mod.json`
//! and of a community-list entry. No field means every system.

/// The names `platforms` may hold, in display order.
pub const ALL: [&str; 3] = ["windows", "macos", "linux"];

/// This build's system, as `platforms` names it.
pub fn current() -> &'static str {
    if cfg!(target_os = "windows") {
        "windows"
    } else if cfg!(target_os = "macos") {
        "macos"
    } else {
        "linux"
    }
}

/// `None` when the list is well formed: not empty, only known names, none
/// twice. Otherwise one line saying what is wrong.
pub fn problem(platforms: &[String]) -> Option<String> {
    if platforms.is_empty() {
        return Some("platforms must name at least one of windows, macos, linux".into());
    }
    for (i, p) in platforms.iter().enumerate() {
        if !ALL.contains(&p.as_str()) {
            return Some(format!(
                "platforms: {p:?} is not one of windows, macos, linux"
            ));
        }
        if platforms[..i].contains(p) {
            return Some(format!("platforms: {p:?} is listed twice"));
        }
    }
    None
}

/// Does a mod with these `platforms` run on `system`? No field: yes.
pub fn runs_on(platforms: Option<&[String]>, system: &str) -> bool {
    platforms.is_none_or(|list| list.iter().any(|p| p == system))
}

/// Does it run on this computer?
pub fn runs_here(platforms: Option<&[String]>) -> bool {
    runs_on(platforms, current())
}

fn display(name: &str) -> &str {
    match name {
        "windows" => "Windows",
        "macos" => "macOS",
        _ => "Linux",
    }
}

/// "Windows only", "Windows and Linux only": what a mod that doesn't run
/// everywhere is for, in display order.
pub fn label(platforms: &[String]) -> String {
    let names: Vec<&str> = ALL
        .iter()
        .filter(|a| platforms.iter().any(|p| p == *a))
        .map(|a| display(a))
        .collect();
    format!("{} only", names.join(" and "))
}

/// The refusal for a mod that doesn't run here, or `None` when it does.
pub fn refusal(name: &str, platforms: Option<&[String]>) -> Option<String> {
    match platforms {
        Some(list) if !runs_here(platforms) => Some(format!(
            "{name} runs on {}, not on {}. Nothing was installed.",
            label(list),
            display(current())
        )),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(names: &[&str]) -> Vec<String> {
        names.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn no_field_runs_everywhere() {
        for system in ALL {
            assert!(runs_on(None, system));
        }
        assert!(runs_here(None));
    }

    #[test]
    fn a_list_runs_only_where_it_says() {
        let w = v(&["windows"]);
        assert!(runs_on(Some(&w), "windows"));
        assert!(!runs_on(Some(&w), "macos"));
        assert!(!runs_on(Some(&w), "linux"));
        let wl = v(&["linux", "windows"]);
        assert!(runs_on(Some(&wl), "linux"));
        assert!(!runs_on(Some(&wl), "macos"));
    }

    #[test]
    fn current_is_a_known_name() {
        assert!(ALL.contains(&current()));
    }

    #[test]
    fn problems_are_named() {
        assert_eq!(problem(&v(&["windows", "macos", "linux"])), None);
        assert!(problem(&[]).unwrap().contains("at least one"));
        assert!(problem(&v(&["Windows"])).unwrap().contains("not one of"));
        assert!(problem(&v(&["win64"])).unwrap().contains("not one of"));
        assert!(problem(&v(&["linux", "linux"])).unwrap().contains("twice"));
    }

    #[test]
    fn labels_follow_display_order() {
        assert_eq!(label(&v(&["windows"])), "Windows only");
        assert_eq!(label(&v(&["linux", "windows"])), "Windows and Linux only");
        assert_eq!(label(&v(&["macos"])), "macOS only");
    }

    #[test]
    fn refusal_only_when_it_does_not_run_here() {
        assert_eq!(refusal("Hello", None), None);
        let everywhere = v(&ALL);
        assert_eq!(refusal("Hello", Some(&everywhere)), None);
        let elsewhere: Vec<String> = ALL
            .iter()
            .filter(|a| **a != current())
            .take(1)
            .map(|a| a.to_string())
            .collect();
        let said = refusal("Hello", Some(&elsewhere)).unwrap();
        assert!(said.starts_with("Hello runs on "), "{said}");
        assert!(said.contains(" only, not on "), "{said}");
        assert!(said.ends_with("Nothing was installed."), "{said}");
    }
}
