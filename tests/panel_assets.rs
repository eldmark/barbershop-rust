//! Fonts are self-hosted: nothing is requested from Google, the files and their licences are served.

use laravel::testing::prelude::*;

#[laravel::test]
async fn the_pages_load_no_font_from_google(app: Application) {
    let page = app.get("/login").await.assert_ok().text();

    assert!(!page.contains("googleapis") && !page.contains("gstatic"));
    assert!(page.contains("/fonts/inter-latin-400-normal.woff2"));
}

#[laravel::test]
async fn the_font_files_and_their_licences_are_served(app: Application) {
    for file in [
        "inter-latin-400-normal.woff2",
        "inter-latin-500-normal.woff2",
        "inter-tight-latin-600-normal.woff2",
        "OFL-Inter.txt",
        "OFL-Inter-Tight.txt",
    ] {
        app.get(format!("/fonts/{file}")).await.assert_ok();
    }
}

#[test]
fn the_stylesheet_declares_every_face_it_uses() {
    let fonts = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/resources/sass/_fonts.scss")).unwrap();
    let theme =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/resources/sass/_variables.scss")).unwrap();

    for family in ["'Inter'", "'Inter Tight'"] {
        assert!(fonts.contains(&format!("@include face({family}")) && theme.contains(family));
    }
    assert!(!fonts.contains("http"), "no remote fonts");
}

/// DESIGN.md: the focus ring is oxide, 2px, in the Bootstrap variables, the global rule and the portal.
#[test]
fn the_focus_ring_is_oxide_everywhere() {
    for file in ["_variables.scss", "_theme.scss", "_portal.scss"] {
        let source = std::fs::read_to_string(format!("resources/sass/{file}")).unwrap();
        for line in source
            .lines()
            .filter(|l| l.contains("focus") || l.contains("outline: 2px"))
        {
            assert!(
                !line.contains("terracotta") && !line.contains("226 117 77"),
                "{file}: {line}"
            );
        }
    }
    let theme = std::fs::read_to_string("resources/sass/_theme.scss").unwrap();
    assert!(theme.contains("outline: 2px solid var(--bb-oxide)"));
    let variables = std::fs::read_to_string("resources/sass/_variables.scss").unwrap();
    assert!(variables.contains("$focus-ring-color: $oxide;"));
}
