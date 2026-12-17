// @vitest-environment jsdom
import { flushPromises, mount } from '@vue/test-utils';
import axios from 'axios';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import PortalBooking from '../../resources/js/portal/PortalBooking.vue';

vi.mock('axios');

const services = [
    { id: 1, name: 'Corte', price: '15.00', minutes: 30 },
    { id: 2, name: 'Barba', price: '10.50', minutes: 45 },
];
const hours = { today: '2027-03-01', last: '2027-03-31', days: [1, 2, 3, 4, 5, 6] };
const grid = {
    open: true,
    employees: [
        { id: 7, name: 'Ana', slots: ['09:00', '09:30', '10:00', '10:30'] },
        { id: 8, name: 'Beto', slots: ['09:30'] },
    ],
};

const open = (props = {}) =>
    mount(PortalBooking, { props: { services, hours, reschedule: null, csrf: 'tok', ...props }, attachTo: document.body });

const pick = async (wrapper, serviceId = 1) => {
    await wrapper.find(`input[type=radio][name=service][value="${serviceId}"]`).setValue();
    await flushPromises();
};

beforeEach(() => {
    vi.resetAllMocks();
    axios.get.mockResolvedValue({ data: grid });
    window.history.pushState({}, '', '/reservar');
    Object.defineProperty(window, 'location', {
        configurable: true,
        value: { assign: vi.fn(), search: '', pathname: '/reservar' },
    });
});

describe('PortalBooking', () => {
    it('lists the services as radios and keeps steps two and three waiting', () => {
        const wrapper = open();

        expect(wrapper.findAll('input[type=radio][name=service]')).toHaveLength(2);
        expect(wrapper.text()).toContain('Corte');
        expect(wrapper.text()).toContain('Q 15.00');
        expect(wrapper.text()).toContain('30 min');
        expect(wrapper.find('[role=radiogroup][data-barber]').exists()).toBe(false);
        expect(wrapper.find('button[type=submit]').attributes('disabled')).toBeDefined();
    });

    it('preselects the service named in the address (?servicio=2)', async () => {
        window.location.search = '?servicio=2';
        const wrapper = open();
        await flushPromises();

        expect(wrapper.find('input[name=service][value="2"]').element.checked).toBe(true);
        expect(axios.get).toHaveBeenCalledWith('/reservar/horarios', expect.objectContaining({ params: expect.objectContaining({ service: 2 }) }));
    });

    it('asks the server for the first open day when a service is chosen and draws a grid per barber', async () => {
        const wrapper = open();
        await pick(wrapper);

        expect(axios.get).toHaveBeenCalledWith('/reservar/horarios', { params: { service: 1, date: '2027-03-01' } });
        const groups = wrapper.findAll('[role=radiogroup][data-barber]');
        expect(groups.map((group) => group.attributes('aria-label'))).toEqual(['Horarios de Ana', 'Horarios de Beto']);
        expect(groups[0].findAll('button[role=radio]').map((button) => button.text())).toEqual(['09:00', '09:30', '10:00', '10:30']);
    });

    it('asks again for another day', async () => {
        const wrapper = open();
        await pick(wrapper);
        await wrapper.find('button[data-day="2027-03-02"]').trigger('click');
        await flushPromises();

        expect(axios.get).toHaveBeenLastCalledWith('/reservar/horarios', { params: { service: 1, date: '2027-03-02' } });
        expect(wrapper.find('button[data-day="2027-03-02"]').attributes('aria-pressed')).toBe('true');
    });

    it('fills the summary and enables the confirmation once a slot is chosen', async () => {
        const wrapper = open();
        await pick(wrapper);
        await wrapper.find('[data-barber="7"] button[data-time="10:00"]').trigger('click');

        const summary = wrapper.find('aside[aria-label="Resumen"]').text();
        expect(summary).toContain('Corte');
        expect(summary).toContain('Ana');
        expect(summary).toContain('lun 1 mar');
        expect(summary).toContain('10:00');
        expect(summary).toContain('Q 15.00');
        expect(wrapper.find('[data-barber="7"] button[data-time="10:00"]').attributes('aria-checked')).toBe('true');
        expect(wrapper.find('button[type=submit]').attributes('disabled')).toBeUndefined();
    });

    it('clears the slot when the service or the day changes', async () => {
        const wrapper = open();
        await pick(wrapper);
        await wrapper.find('[data-barber="7"] button[data-time="10:00"]').trigger('click');
        await pick(wrapper, 2);

        expect(wrapper.find('button[type=submit]').attributes('disabled')).toBeDefined();
    });

    it('moves focus along the grid with the arrow keys (roving tabindex)', async () => {
        const wrapper = open();
        await pick(wrapper);
        const buttons = wrapper.findAll('[data-barber="7"] button[role=radio]');

        expect(buttons.map((button) => button.attributes('tabindex'))).toEqual(['0', '-1', '-1', '-1']);
        await buttons[0].trigger('keydown', { key: 'ArrowRight' });
        expect(document.activeElement).toBe(buttons[1].element);
        expect(buttons[1].attributes('tabindex')).toBe('0');
        expect(buttons[0].attributes('tabindex')).toBe('-1');
        await buttons[1].trigger('keydown', { key: 'End' });
        expect(document.activeElement).toBe(buttons[3].element);
    });

    it('posts the booking with the CSRF token and goes where the server says', async () => {
        axios.post.mockResolvedValue({ data: { redirect: '/mis-reservas' } });
        const wrapper = open();
        await pick(wrapper);
        await wrapper.find('[data-barber="8"] button[data-time="09:30"]').trigger('click');
        await wrapper.find('form').trigger('submit');
        await flushPromises();

        expect(axios.post).toHaveBeenCalledWith(
            '/reservar',
            { service_id: 1, employee_id: 8, date: '2027-03-01', time: '09:30' },
            { headers: { Accept: 'application/json', 'X-CSRF-TOKEN': 'tok' } },
        );
        expect(window.location.assign).toHaveBeenCalledWith('/mis-reservas');
    });

    it('says the slot was taken on a 409 and reloads the grid', async () => {
        axios.post.mockRejectedValue({ response: { status: 409 } });
        const wrapper = open();
        await pick(wrapper);
        await wrapper.find('[data-barber="7"] button[data-time="10:00"]').trigger('click');
        await wrapper.find('form').trigger('submit');
        await flushPromises();

        expect(wrapper.find('[role=alert]').text()).toContain('acaba de ocupar');
        expect(axios.get).toHaveBeenCalledTimes(2);
        expect(window.location.assign).not.toHaveBeenCalled();
        expect(wrapper.find('button[type=submit]').attributes('disabled')).toBeDefined();
    });

    it('says when the shop is closed that day', async () => {
        axios.get.mockResolvedValue({ data: { open: false, employees: [] } });
        const wrapper = open();
        await pick(wrapper);

        expect(wrapper.text()).toContain('No atendemos ese día');
    });

    it('says when nobody has a free slot', async () => {
        axios.get.mockResolvedValue({ data: { open: true, employees: [{ id: 7, name: 'Ana', slots: [] }] } });
        const wrapper = open();
        await pick(wrapper);

        expect(wrapper.text()).toContain('Sin horarios libres');
    });

    it('labels the three steps and every field', async () => {
        const wrapper = open();
        await pick(wrapper);

        expect(wrapper.findAll('h2').map((heading) => heading.text())).toEqual(
            expect.arrayContaining([expect.stringContaining('Servicio'), expect.stringContaining('Barbero y hora')]),
        );
        expect(wrapper.find('aside[aria-label="Resumen"] h2').text()).toContain('Confirmar');
        expect(wrapper.find('fieldset legend').exists()).toBe(true);
    });
});

describe('PortalBooking, rescheduling', () => {
    const reschedule = 9;

    it('fixes the service, asks the grid to ignore the reservation, and posts to the move route', async () => {
        axios.post.mockResolvedValue({ data: { redirect: '/mis-reservas' } });
        const wrapper = open({ services: [services[0]], reschedule });
        await flushPromises();

        expect(wrapper.find('input[name=service]').exists()).toBe(false);
        expect(wrapper.text()).toContain('Reprogramar');
        expect(axios.get).toHaveBeenCalledWith('/reservar/horarios', { params: { service: 1, date: '2027-03-01', reschedule: 9 } });
        await wrapper.find('[data-barber="7"] button[data-time="09:00"]').trigger('click');
        await wrapper.find('form').trigger('submit');
        await flushPromises();

        expect(axios.post).toHaveBeenCalledWith(
            '/mis-reservas/9/reprogramar',
            { employee_id: 7, date: '2027-03-01', time: '09:00' },
            { headers: { Accept: 'application/json', 'X-CSRF-TOKEN': 'tok' } },
        );
    });
});
