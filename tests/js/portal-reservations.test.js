// @vitest-environment jsdom
import { flushPromises, mount } from '@vue/test-utils';
import axios from 'axios';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import PortalReservations from '../../resources/js/portal/PortalReservations.vue';

vi.mock('axios');

const row = (overrides) => ({
    id: 1, date: '2027-03-02', time: '10:00', status: 'pending', service: 'Corte', price: '15.00', minutes: 30,
    employee: 'Ana', editable: true, ...overrides,
});
const reservations = [
    row({ id: 1 }),
    row({ id: 2, date: '2027-02-01', status: 'completed', editable: false, service: 'Barba', price: '10.50' }),
    row({ id: 3, date: '2027-01-05', status: 'cancelled', editable: false }),
];
const open = (props = {}) => mount(PortalReservations, { props: { reservations, csrf: 'tok', ...props } });

beforeEach(() => {
    vi.resetAllMocks();
    Object.defineProperty(window, 'location', { configurable: true, value: { assign: vi.fn(), reload: vi.fn() } });
});

describe('PortalReservations', () => {
    it('lists each reservation with its status as a chip, in Spanish', () => {
        const wrapper = open();
        const chips = wrapper.findAll('.chip').map((chip) => [chip.text(), chip.classes().filter((name) => name.startsWith('chip-'))[0]]);

        expect(chips).toEqual([
            ['Pendiente', 'chip-pending'],
            ['Completada', 'chip-completed'],
            ['Cancelada', 'chip-cancelled'],
        ]);
        expect(wrapper.text()).toContain('mar 2 mar');
        expect(wrapper.text()).toContain('Ana');
        expect(wrapper.text()).toContain('Q 10.50');
    });

    it('offers to move or cancel only the editable ones', () => {
        const wrapper = open();

        expect(wrapper.findAll('a[href$="/reprogramar"]').map((link) => link.attributes('href'))).toEqual(['/mis-reservas/1/reprogramar']);
        expect(wrapper.findAll('button[data-action=cancel]')).toHaveLength(1);
    });

    it('asks before cancelling, then cancels and shows the new status', async () => {
        axios.post.mockResolvedValue({ data: { redirect: '/mis-reservas' } });
        const wrapper = open();
        await wrapper.find('button[data-action=cancel]').trigger('click');

        expect(wrapper.text()).toContain('¿Cancelar esta reserva?');
        expect(axios.post).not.toHaveBeenCalled();
        await wrapper.find('button[data-action=confirm-cancel]').trigger('click');
        await flushPromises();

        expect(axios.post).toHaveBeenCalledWith('/mis-reservas/1/cancelar', {}, { headers: { Accept: 'application/json', 'X-CSRF-TOKEN': 'tok' } });
        expect(wrapper.findAll('.chip').map((chip) => chip.text())).toEqual(['Cancelada', 'Completada', 'Cancelada']);
        expect(wrapper.find('button[data-action=cancel]').exists()).toBe(false);
    });

    it('keeps the reservation when the user changes their mind', async () => {
        const wrapper = open();
        await wrapper.find('button[data-action=cancel]').trigger('click');
        await wrapper.find('button[data-action=keep]').trigger('click');

        expect(wrapper.text()).not.toContain('¿Cancelar esta reserva?');
        expect(axios.post).not.toHaveBeenCalled();
    });

    it('shows a message when the server refuses', async () => {
        axios.post.mockRejectedValue({ response: { status: 409 } });
        const wrapper = open();
        await wrapper.find('button[data-action=cancel]').trigger('click');
        await wrapper.find('button[data-action=confirm-cancel]').trigger('click');
        await flushPromises();

        expect(wrapper.find('[role=alert]').text()).toContain('ya no se puede cancelar');
        expect(wrapper.findAll('.chip')[0].text()).toBe('Pendiente');
    });

    it('invites to book when there is nothing yet', () => {
        const wrapper = open({ reservations: [] });

        expect(wrapper.text()).toContain('Todavía no tienes reservas');
        expect(wrapper.find('a[href="/reservar"]').exists()).toBe(true);
    });

    it('always offers a way to book again', () => {
        expect(open().find('a[href="/reservar"]').text()).toContain('Reservar');
    });
});
