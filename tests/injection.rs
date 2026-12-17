use app::view::neutralise_vue_delimiters;
use laravel::prelude::*;
use laravel::testing::prelude::*;
use laravel::view::minijinja::{Environment, context};

const ZERO_WIDTH_SPACE: char = '\u{200b}';
const PAYLOAD: &str = "{{ 1+1 }} {{ constructor.constructor('alert(1)')() }}";

fn app_named_after_the_payload() -> Application {
    app::testing::configure().with_env("APP_NAME", PAYLOAD).create()
}

/// The home page, as the seeded god user sees it.
async fn home(app: &Application) -> laravel::testing::TestResponse {
    let god = app::models::User::query()
        .filter(app::models::User::email.eq(app::testing::GOD_EMAIL))
        .first()
        .await
        .unwrap()
        .expect("the god user is seeded");

    app.get("/home").acting_as(&god).await
}

#[laravel::test(app = app_named_after_the_payload)]
async fn printed_values_never_reach_vue_as_interpolations(app: Application) {
    let response = home(&app).await;
    let html = response.text();

    assert!(!html.contains("{{"), "a printed value kept its Vue delimiter:\n{html}");
}

#[laravel::test(app = app_named_after_the_payload)]
async fn neutralised_values_stay_readable(app: Application) {
    let response = home(&app).await;
    let text = response.text().replace(ZERO_WIDTH_SPACE, "");

    assert!(text.contains("<h1 class=\"h4\">{{ 1+1 }} {{ constructor.constructor(&#039;alert(1)&#039;)() }}</h1>"));
}

#[test]
fn every_opening_delimiter_is_broken_even_when_braces_repeat() {
    let broken = neutralise_vue_delimiters("a {{{ b }}} {");

    assert!(!broken.contains("{{"));
    assert_eq!(broken.replace(ZERO_WIDTH_SPACE, ""), "a {{{ b }}} {");
}

#[test]
fn text_without_delimiters_is_untouched() {
    assert_eq!(neutralise_vue_delimiters("{ a } }}"), "{ a } }}");
}

#[test]
fn the_environment_neutralises_text_but_keeps_json_props_and_safe_markup() {
    let mut environment = Environment::new();
    environment.set_auto_escape_callback(|_| laravel::view::minijinja::AutoEscape::Html);
    app::view::configure(&mut environment);

    let rendered = environment
        .render_str(
            "<p>{{ name }}</p><x :user='{{ user|tojson }}'>{{ trusted|safe }}{% raw %}{{ vue }}{% endraw %}",
            context! { name => PAYLOAD, user => context! { name => PAYLOAD }, trusted => "<b>{{ ok }}</b>" },
        )
        .unwrap();

    let user = rendered
        .split(":user='")
        .nth(1)
        .and_then(|rest| rest.split('\'').next())
        .unwrap();
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(user).unwrap()["name"],
        PAYLOAD
    );
    assert!(rendered.starts_with(&format!("<p>{{{ZERO_WIDTH_SPACE}{{ 1+1 }}")));
    assert!(rendered.contains("<b>{{ ok }}</b>"), "`safe` is the documented opt-out");
    assert!(
        rendered.ends_with("{{ vue }}"),
        "`raw` blocks are template text, not printed values"
    );
}
