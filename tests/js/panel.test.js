// @vitest-environment jsdom
import { mount } from '@vue/test-utils';
import axios from 'axios';
import { afterEach, describe, expect, it, vi } from 'vitest';
import DashboardPanel from '../../resources/js/components/DashboardPanel.vue';
import ReservationsAgenda from '../../resources/js/components/ReservationsAgenda.vue';
import SaleForm from '../../resources/js/components/SaleForm.vue';
import SaleInvoice from '../../resources/js/components/SaleInvoice.vue';
import { money } from '../../resources/js/format';

afterEach(() => vi.restoreAllMocks());

const setup = {
    products: [{ id: 1, name: 'Gel', price: '10.00', stock: 3 }],
    services: [{ id: 7, name: 'Corte', price: '25.00', stock: null }],
    clients: [{ id: 2, name: 'Ana' }],
    employees: [{ id: 3, name: 'Beto' }],
    me: 3,
    today: '2026-06-01',
};

async function fill(wrapper) {
    await wrapper.find('#s-client').setValue(2);
    await wrapper.findAll('button').find((b) => b.text() === 'Agregar producto').trigger('click');
    await wrapper.findAll('button').find((b) => b.text() === 'Agregar servicio').trigger('click');
    const [product, service] = wrapper.findAll('tbody select');
    await product.setValue(1);
    await service.setValue(7);
}

describe('the sale form', () => {
    it('adds the lines up live and prices them from the catalog', async () => {
        const wrapper = mount(SaleForm, { props: { setup, csrf: 'x' } });
        await fill(wrapper);
        expect(wrapper.find('[data-testid=total]').text()).toBe(money(35));

        await wrapper.findAll('tbody input')[0].setValue(2);
        expect(wrapper.find('[data-testid=total]').text()).toBe(money(45));
    });

    it('offers the final consumer and posts a sale without client', async () => {
        const post = vi.spyOn(axios, 'post').mockResolvedValue({ data: { id: 1 } });
        const wrapper = mount(SaleForm, { props: { setup, csrf: 'x' } });
        await fill(wrapper);
        await wrapper.find('#s-client').setValue('');
        expect(wrapper.find('#s-client').text()).toContain('Consumidor final');
        expect(wrapper.find('button[type=submit]').attributes('disabled')).toBeUndefined();

        await wrapper.find('form').trigger('submit');
        expect(post.mock.calls[0][1].client_id).toBeNull();
    });

    it('shows a stock error inline and blocks the submit', async () => {
        const wrapper = mount(SaleForm, { props: { setup, csrf: 'x' } });
        await fill(wrapper);
        await wrapper.findAll('tbody input')[0].setValue(5);

        expect(wrapper.text()).toContain('Solo hay 3 en existencia.');
        expect(wrapper.find('button[type=submit]').attributes('disabled')).toBeDefined();
    });

    it('shows the server refusal inline', async () => {
        vi.spyOn(axios, 'post').mockRejectedValue({ response: { data: { message: 'Insufficient stock for Gel' } } });
        const wrapper = mount(SaleForm, { props: { setup, csrf: 'x' } });
        await fill(wrapper);
        await wrapper.find('form').trigger('submit');
        await vi.waitFor(() => expect(wrapper.find('[role=alert]').text()).toContain('Insufficient stock for Gel'));
    });
});

describe('the invoice', () => {
    const view = { sale: { id: 9, date: '2026-06-01', total: '35.00', client: 'Ana', client_email: 'a@x', employee: 'Beto', reservation_id: null, voided: false }, products: [{ name: 'Gel', quantity: 1, unit_price: '10.00', subtotal: '10.00' }], services: [] };

    it('offers voiding only to who may', () => {
        expect(mount(SaleInvoice, { props: { invoice: { view, can_void: true }, csrf: 'x' } }).text()).toContain('Anular venta');
        expect(mount(SaleInvoice, { props: { invoice: { view, can_void: false }, csrf: 'x' } }).text()).not.toContain('Anular venta');
    });

    it('marks a voided sale and hides the button', () => {
        const voided = { ...view, sale: { ...view.sale, voided: true } };
        const text = mount(SaleInvoice, { props: { invoice: { view: voided, can_void: true }, csrf: 'x' } }).text();
        expect(text).toContain('Anulada');
        expect(text).not.toContain('Anular venta');
    });
});

describe('the agenda', () => {
    const agenda = (can) => ({
        date: '2026-06-01', previous: '2026-05-31', next: '2026-06-02',
        employees: [{ id: 3, name: 'Beto' }, { id: 4, name: 'Carla' }],
        clients: [{ id: 2, name: 'Ana' }], services: [{ id: 7, name: 'Corte', price: '25.00' }],
        blocks: [{ id: 1, time: '10:00', status: 'pending', employee_id: 3, client: 'Ana', service: 'Corte', duration_minutes: 30, billable: true }],
        can,
    });
    const closed = (status, billable, can) => {
        const base = agenda(can);
        base.blocks[0] = { ...base.blocks[0], status, billable };
        return base;
    };

    it('draws a column per employee and a block with its oxide-bordered class at the right height', () => {
        const wrapper = mount(ReservationsAgenda, { props: { agenda: agenda({ create: true, update: true, invoice: true }), csrf: 'x' } });
        expect(wrapper.findAll('.agenda-employee').map((e) => e.text())).toEqual(['Beto', 'Carla']);
        const block = wrapper.find('.agenda-block');
        expect(block.element.style.top).toBe('112px'); // two hours after 08:00 at 56px
        expect(wrapper.findAll('.agenda-column')[1].findAll('.agenda-block')).toHaveLength(0);
    });

    it('offers Facturar on a completed reservation that was never billed, only to who may invoice', async () => {
        const open = async (status, billable, can) => {
            const wrapper = mount(ReservationsAgenda, { props: { agenda: closed(status, billable, can), csrf: 'x' } });
            await wrapper.find('.agenda-block').trigger('click');
            return wrapper.text();
        };
        const may = { create: true, update: true, invoice: true };
        expect(await open('completed', true, may)).toContain('Facturar');
        expect(await open('completed', false, may)).not.toContain('Facturar');
        expect(await open('cancelled', false, may)).not.toContain('Facturar');
        expect(await open('completed', true, { ...may, invoice: false })).not.toContain('Facturar');
    });

    it('hides the actions the role lacks', async () => {
        const wrapper = mount(ReservationsAgenda, { props: { agenda: agenda({ create: false, update: false, invoice: false }), csrf: 'x' } });
        expect(wrapper.text()).not.toContain('Nueva reserva');
        await wrapper.find('.agenda-block').trigger('click');
        expect(wrapper.text()).not.toContain('Completar');
        expect(wrapper.text()).not.toContain('Cancelar reserva');
    });
});

describe('the dashboard', () => {
    it('shows the numbers and one bar per day', () => {
        const board = {
            revenue_today: '98.00', sales_today: 2, reservations_today: 2, pending_today: 1, low_stock_count: 1,
            low_stock: [{ name: 'Cera', stock: 2, min_stock: 5 }], top_products: [{ name: 'Gel', units: 4 }], top_services: [],
            revenue_days: Array.from({ length: 14 }, (_, i) => ({ date: `2031-03-${String(i + 1).padStart(2, '0')}`, total: i === 13 ? '98.00' : '0.00' })),
        };
        const wrapper = mount(DashboardPanel, { props: { board } });
        expect(wrapper.text()).toContain(money(98));
        expect(wrapper.findAll('.chart-bar')).toHaveLength(1);
        expect(wrapper.text()).toContain('Cera');
        expect(wrapper.text()).toContain('Sin servicios vendidos.');
    });
});

describe('money', () => {
    it('is quetzales with thousands separators', () => {
        expect(money(1234.5)).toBe('Q 1,234.50');
        expect(money('35')).toBe('Q 35.00');
        expect(money(null)).toBe('Q 0.00');
    });
});
