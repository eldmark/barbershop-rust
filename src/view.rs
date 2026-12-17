use std::borrow::Cow;

use laravel::view::minijinja::value::Value;
use laravel::view::minijinja::{AutoEscape, Environment, Error, Output, State, escape_formatter};

/// Zero-width space: it survives HTML parsing, so Vue's compiler reads `{`, `U+200B`, `{` and no interpolation starts.
const ZERO_WIDTH_SPACE: char = '\u{200b}';

/// Registers the output formatter that stops printed values from becoming Vue interpolations, and the `money` filter.
/// See docs/decisions/0001-neutralise-vue-delimiters-in-printed-values.md.
pub fn configure(environment: &mut Environment<'static>) {
    environment.set_formatter(format);
    environment.add_filter("money", |amount: String| crate::money::quetzales(&amount));
}

/// Breaks every `{{` in `text` by inserting a zero-width space between the braces.
pub fn neutralise_vue_delimiters(text: &str) -> Cow<'_, str> {
    if !text.contains("{{") {
        return Cow::Borrowed(text);
    }

    let mut broken = String::with_capacity(text.len() + 4);
    let mut chars = text.chars().peekable();
    while let Some(character) = chars.next() {
        broken.push(character);
        if character == '{' && chars.peek() == Some(&'{') {
            broken.push(ZERO_WIDTH_SPACE);
        }
    }

    Cow::Owned(broken)
}

/// Mirrors the framework's formatter (`None` prints nothing, booleans print `true`/`false`, `safe` markup
/// is trusted) and breaks Vue delimiters in everything else, after the framework's own HTML escaping.
fn format(out: &mut Output<'_>, state: &State<'_, '_>, value: &Value) -> Result<(), Error> {
    if value.is_none() {
        return Ok(());
    }
    if value.kind() == laravel::view::minijinja::value::ValueKind::Bool {
        return Ok(out.write_str(if value.is_true() { "true" } else { "false" })?);
    }
    if state.auto_escape() != AutoEscape::Html || value.is_safe() {
        return escape_formatter(out, state, value);
    }

    let escaped = state.apply_filter("escape", std::slice::from_ref(value))?;
    let text = escaped.to_string();
    escape_formatter(
        out,
        state,
        &Value::from_safe_string(neutralise_vue_delimiters(&text).into_owned()),
    )
}
