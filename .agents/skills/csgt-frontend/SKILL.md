---
name: csgt-frontend
description: Builds pages for CSGT apps as server-rendered MiniJinja views that mount Vue 3 components inside the `<csgt-layout>` component of `@csgt/sidebar`, with Bootstrap 5.3 and Vite. Use when adding or changing pages, layouts, menus, Vue components, styles, or frontend assets.
---

# csgt Frontend

Pages are MiniJinja templates, not Inertia pages. The server renders HTML containing Vue custom elements; Vue mounts on `#app` in the browser and renders the sidebar, header, and content. Read `views.md` and `templates.md` in the installed `laravel-rust` docs before using template APIs.

## Layout

`resources/views/layouts/app.html` is the single layout:

```html
<div id="app">
    <csgt-layout app-name="{{ app_name }}" :user='{{ user|tojson }}' :menu='{{ menu|tojson }}' csrf="{{ csrf_token() }}">
        <template #title>...</template>
        {% block content %}{% endblock %}
    </csgt-layout>
</div>
```

- Props: `app-name`, `logo`, `user`, `menu`, `profile-url`, `logout-url`, `csrf`, `profile-active`, `guest`, `translations`. Slots: `brand`, `header-actions`, `menu`, `sidebar-footer`, `title`, `breadcrumb`, `footer`, and the default slot for content. With `guest`, only the default slot renders, centered (login pages).
- Menu nodes are `{label, icon, url, active, children}`. The server decides which leaf is `active`. For guests pass `guest` and `menu = []`.
- Pass JSON props in **single-quoted** attributes with `|tojson` (`:menu='{{ menu|tojson }}'`). Never put `tojson` in a double-quoted attribute: it does not escape double quotes, so user data could break out of the attribute and execute in Vue's compiler.
- `app_name` is shared with every view in `src/app.rs` (`with_views`). Per-request data (the user) goes through `laravel::view::share` in a middleware, or in the handler's `data!`.
- A raw `{{ ... }}` meant for Vue (not MiniJinja) must be wrapped in `{% raw %}...{% endraw %}`.
- Vue compiles the server-rendered DOM, so a printed value containing `{{ ... }}` would run as a Vue interpolation. `src/view.rs` sets a global MiniJinja formatter that inserts a zero-width space between the braces of every printed value, so `{{ user.name }}` is safe by default and components inside the content keep working. Do not bypass it: no `|safe`, `Html::raw`, or `|tojson`/`|js` in text content with untrusted data, and never put user data into a Vue template string built in JavaScript. Pass data to components as single-quoted `|tojson` props. See `docs/decisions/0001-neutralise-vue-delimiters-in-printed-values.md`; `npm test` and `tests/injection.rs` cover it.

## Adding a page

1. Write the failing test in `tests/` (`app.get("/x").await.assert_ok().assert_view_is("x")`), run it, see it fail.
2. Add the route in `src/routes/web.rs` and a lean handler in `src/http/handlers/` returning `view("x", data! { ... })`.
3. Add `resources/views/x.html` with `{% extends "layouts.app" %}` and fill `title`, `page_title`, `breadcrumb`, and `content` blocks.
4. For interactivity, write a Vue single-file component in `resources/js/components/`, register it in `resources/js/app.js` (`app.component('users-index', UsersIndex)`), and use it in the content block with props passed as above: `<users-index :rows='{{ rows|tojson }}'></users-index>`. Component tags in templates must be kebab-case and explicitly closed.

## Assets

- Entry points are `resources/sass/app.scss` and `resources/js/app.js`, loaded by `{{ vite("resources/sass/app.scss", "resources/js/app.js") }}` and listed in `vite.config.js`. Add any new entry to `input` there.
- `app.scss` compiles Bootstrap from source after `_variables.scss`, so override Bootstrap variables there, and imports `@csgt/sidebar/sidebar` without the `.css` extension so Sass inlines it in order.
- The `vue` alias to `vue/dist/vue.esm-bundler.js` is required because templates are compiled in the browser from the DOM.
- `npm run build` writes `public/build`; `npm run dev:vite` serves with hot reload. Without a build, `vite(...)` still renders and tests pass.
- No jQuery, DataTables, Inertia, React, or Tailwind.
