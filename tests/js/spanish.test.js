// @vitest-environment jsdom
import { mount } from '@vue/test-utils';
import CsgtSidebar from '@csgt/sidebar/vue';
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import messages from '../../resources/js/lang/es.js';

const login = () =>
    mount(
        { template: '<csgt-login action="/login" csrf="x" forgot-url="/password/reset" register-url="/register" />' },
        { global: { plugins: [[CsgtSidebar, { messages }]] } },
    );

describe('the csgt-auth screens in Spanish', () => {
    it('login shows Spanish labels', () => {
        const text = login().text();
        for (const word of ['Correo electrónico', 'Contraseña', 'Recordarme', '¿Olvidaste tu contraseña?', 'Ingresar', 'Registrarse']) {
            expect(text).toContain(word);
        }
        expect(text).not.toContain('Email Address');
    });

    it('translates every key the auth screens and the layout use', () => {
        for (const key of ['Confirm Password', 'Reset Password', 'Send Password Reset Link', 'Back to login', 'Verify Your Email Address', 'Log out', 'Profile', 'Search menu', 'Main menu', 'No matching items.']) {
            expect(messages[key], key).toBeTruthy();
        }
    });

    it('app.js installs them', () => {
        expect(readFileSync(new URL('../../resources/js/app.js', import.meta.url), 'utf8')).toContain('app.use(CsgtSidebar, { messages })');
    });
});
