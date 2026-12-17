import { readdirSync, readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { compileScript, compileTemplate, parse } from 'vue/compiler-sfc';

const root = new URL('../../resources/js/vendor/', import.meta.url);
const components = ['csgt-crud', 'csgt-admin'].flatMap((directory) =>
    readdirSync(new URL(`${directory}/`, root)).map((file) => [`${directory}/${file}`, new URL(`${directory}/${file}`, root)]),
);

describe('the published package components', () => {
    it('are there', () => {
        expect(components.length).toBeGreaterThanOrEqual(6);
    });

    it.each(components)('%s compiles', (name, url) => {
        const { descriptor, errors } = parse(readFileSync(url, 'utf8'), { filename: name });
        expect(errors).toEqual([]);

        const script = compileScript(descriptor, { id: name });
        const template = compileTemplate({ source: descriptor.template.content, filename: name, id: name, compilerOptions: { bindingMetadata: script.bindings } });
        expect(template.errors).toEqual([]);
    });

    it('never print a record into the page: forms read what they show from state', () => {
        const forms = ['csgt-admin/UsersEdit.vue', 'csgt-admin/RolesEdit.vue', 'csgt-admin/Profile.vue'];
        for (const name of forms) {
            const source = readFileSync(new URL(name, root), 'utf8');
            expect(source).toContain('axios.get');
        }
    });
});
