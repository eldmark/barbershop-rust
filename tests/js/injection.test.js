import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { compile, parse } from '@vue/compiler-dom';

const NodeTypes = { ELEMENT: 1, INTERPOLATION: 5 };
const page = readFileSync(new URL('./fixtures/injected-page.html', import.meta.url), 'utf8');

function walk(node, visit) {
    visit(node);
    (node.children ?? []).forEach((child) => typeof child === 'object' && walk(child, visit));
}

function collect(html, type) {
    const found = [];
    walk(parse(html), (node) => node.type === type && found.push(node));
    return found;
}

describe('server-rendered pages compiled by the Vue runtime compiler', () => {
    it('produces no interpolation from a neutralised user value', () => {
        expect(collect(page, NodeTypes.INTERPOLATION)).toEqual([]);
        expect(compile(page).code).not.toContain('_toDisplayString');
    });

    it('keeps the visible text readable', () => {
        const text = collect(page, NodeTypes.ELEMENT).find((node) => node.tag === 'h1').children[0].content;
        expect(text.replaceAll('​', '')).toBe('{{ 1+1 }}');
    });

    it('still compiles a deliberate component inside the content', () => {
        const component = collect(page, NodeTypes.ELEMENT).find((node) => node.tag === 'users-index');
        expect(component).toBeDefined();
        expect(compile(page).code).toContain('_resolveComponent("users-index")');
    });

    it('keeps JSON props as inert JavaScript string literals', () => {
        const layout = collect(page, NodeTypes.ELEMENT).find((node) => node.tag === 'csgt-layout');
        const user = layout.props.find((prop) => prop.name === 'bind' && prop.arg.content === 'user');
        const value = new Function(`return (${user.exp.content});`)();
        expect(value).toEqual({ name: "{{ constructor.constructor('alert(1)')() }}" });
    });

    it('would interpolate the same value if it were not neutralised (guards the test)', () => {
        const raw = page.replaceAll('​', '');
        expect(collect(raw, NodeTypes.INTERPOLATION).length).toBeGreaterThan(0);
    });
});
