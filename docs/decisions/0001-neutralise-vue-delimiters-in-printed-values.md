# 0001. Neutralise Vue delimiters in every printed value

- Status: accepted
- Date: 2026-12-15

## Context

Pages are MiniJinja templates rendered on the server. `resources/js/app.js` mounts Vue 3 with the runtime compiler on `#app`, so Vue compiles the server-rendered DOM as a template. MiniJinja HTML-escapes `{{ value }}`, but a value such as a user's name `{{ constructor.constructor('alert(1)')() }}` still contains `{{ ... }}`, which Vue reads as an interpolation and executes (client-side template injection).

Constraints:

- HTML entities cannot help. Vue compiles from the parsed DOM, and the browser decodes `&#123;&#123;` to `{{` before Vue reads it.
- Vue 3 interpolates only text nodes. Plain attribute values are never interpolated; only bound ones (`:attr`, `v-*`) are evaluated, and those are JavaScript expressions.
- Vue components must keep working inside page content, so a blanket `v-pre` on the content area is not an option.
- `laravel-rust` 0.3 exposes `ViewConfig::minijinja(|environment| ...)` (templates.md, "Custom filters and functions"), run after the framework sets its own formatter (`laravel-rust-http-0.3.0/src/view/jinja.rs`). `Environment::set_formatter` is therefore available, and the formatter does not know whether it writes text or an attribute.

Options considered:

| Option | Text | Attribute | Verdict |
| --- | --- | --- | --- |
| Comment break `{<!-- -->{` | Invisible, readable | Visible garbage, and it breaks `value="..."`; also literal inside `<title>` and `<textarea>` | Rejected |
| `v-pre` wrapper element around each value | Works, but needs an element and context knowledge | Invalid | Rejected, a formatter cannot emit it |
| Zero-width space between the braces (`{U+200B{`) | Invisible, copy-paste keeps an invisible character | Harmless for display, adds an invisible character to the value | Chosen |
| Filter people must remember | n/a | n/a | Rejected, easy to forget |

## Decision

`src/view.rs` registers an output formatter (`views.minijinja(crate::view::configure)` in `src/app.rs`). For every printed value that is not marked `safe`, it applies the framework's own `escape` filter and then inserts U+200B between every `{` that is followed by another `{`. `None`, booleans, and `safe` values keep the framework behaviour, so `tojson`, `js`, `vite()`, `Html::raw`, and `attributes()` are unaffected.

JSON props (`:menu='{{ menu|tojson }}'`) keep working: `tojson` returns a safe value, and a JSON string literal is a valid and inert JavaScript expression as long as the attribute stays single-quoted.

To print Vue syntax on purpose, write it as template text inside `{% raw %}...{% endraw %}`; it is not a printed value.

## Consequences

- The fix is global; no template needs a filter. New templates are covered by default.
- Text stays readable. Copying text that contained `{{` carries an invisible U+200B; searching for the exact `{{` string in the page will not match.
- A value printed into an attribute that must round-trip exactly (for example `value="{{ x }}"` of a form field) gains the invisible character when it contains `{{`. Rare, and accepted over the alternative of breaking attributes.
- Not covered: values passed through `|safe` or `Html::raw` (trusted markup by definition), `tojson` or `js` output placed in text content instead of a single-quoted attribute, and JSON props that the Vue component later prints with its own template. Keep untrusted data out of those.
- The formatter mirrors the framework's `None` and boolean handling. Re-check `format` in `laravel-rust-http` `view/jinja.rs` when upgrading `laravel-rust`.
