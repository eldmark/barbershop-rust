<script setup>
import { computed, reactive, ref } from 'vue';
import axios from 'axios';
import { clock, minutesOf, problem, statusLabel } from '../format';

const props = defineProps({
    agenda: { type: Object, required: true },
    csrf: { type: String, required: true },
});

const OPENS = 8 * 60;
const CLOSES = 20 * 60;
const HOUR = 56; // px per hour

const headers = { 'X-CSRF-TOKEN': props.csrf, Accept: 'application/json' };
const hours = Array.from({ length: (CLOSES - OPENS) / 60 }, (_, index) => OPENS + index * 60);
const height = ((CLOSES - OPENS) / 60) * HOUR;

const selected = ref(null);
const creating = ref(false);
const error = ref('');
const busy = ref(false);

const form = reactive({ time: '10:00', client_id: '', employee_id: '', service_id: '', date: props.agenda.date });
const move = reactive({ date: props.agenda.date, time: '', employee_id: '' });

const columns = computed(() =>
    props.agenda.employees.map((employee) => ({
        employee,
        blocks: props.agenda.blocks.filter((block) => block.employee_id === employee.id),
    })),
);

const place = (block) => {
    const start = minutesOf(block.time);
    return {
        top: `${((start - OPENS) / 60) * HOUR}px`,
        height: `${Math.max((block.duration_minutes / 60) * HOUR - 2, 22)}px`,
    };
};

const range = (block) => `${block.time}-${clock(minutesOf(block.time) + block.duration_minutes)}`;
const goTo = (date) => {
    window.location.href = `/operation/reservations?date=${date}`;
};

function pick(block) {
    creating.value = false;
    error.value = '';
    selected.value = block;
    move.date = props.agenda.date;
    move.time = block.time;
    move.employee_id = block.employee_id;
}

function startCreating(employeeId = '', time = '10:00') {
    selected.value = null;
    error.value = '';
    creating.value = true;
    form.employee_id = employeeId;
    form.time = time;
}

function slotClick(event, employeeId) {
    if (!props.agenda.can.create) return;
    const offset = event.offsetY;
    const minutes = OPENS + Math.floor((offset / HOUR) * 2) * 30;
    startCreating(employeeId, clock(minutes));
}

async function send(request) {
    error.value = '';
    busy.value = true;
    try {
        await request();
        window.location.reload();
    } catch (failure) {
        error.value = problem(failure);
    } finally {
        busy.value = false;
    }
}

const create = () =>
    send(() =>
        axios.post('/operation/reservations', {
            ...form,
            client_id: Number(form.client_id),
            employee_id: Number(form.employee_id),
            service_id: Number(form.service_id),
        }, { headers }),
    );
const reschedule = () =>
    send(() =>
        axios.put(`/operation/reservations/${selected.value.id}`, { ...move, employee_id: Number(move.employee_id) }, { headers }),
    );
const act = (action) => send(() => axios.post(`/operation/reservations/${selected.value.id}/${action}`, {}, { headers }));
const invoice = () =>
    send(async () => {
        const { data } = await axios.post('/operation/invoices', { reservation_id: selected.value.id }, { headers });
        window.location.href = `/operation/sales/${data.sale_id}`;
        await new Promise(() => {});
    });
</script>

<template>
    <section class="agenda">
        <div class="agenda-bar">
            <div class="agenda-nav">
                <a class="btn btn-outline-secondary btn-sm" :href="`/operation/reservations?date=${agenda.previous}`" aria-label="Día anterior">&larr;</a>
                <input class="form-control form-control-sm tabular" type="date" :value="agenda.date" aria-label="Día" @change="goTo($event.target.value)">
                <a class="btn btn-outline-secondary btn-sm" :href="`/operation/reservations?date=${agenda.next}`" aria-label="Día siguiente">&rarr;</a>
            </div>
            <div class="agenda-actions">
                <a class="link-grow" href="/operation/reservations/list">Ver lista con filtros</a>
                <button v-if="agenda.can.create" type="button" class="btn btn-primary btn-sm" @click="startCreating()">Nueva reserva</button>
            </div>
        </div>

        <p v-if="!agenda.employees.length" class="text-body-secondary">No hay empleados con el rol de empleado todavía.</p>

        <div v-else class="agenda-grid" :style="{ '--columns': columns.length }">
            <div class="agenda-head">
                <div class="agenda-gutter"></div>
                <div v-for="column in columns" :key="column.employee.id" class="agenda-employee">{{ column.employee.name }}</div>
            </div>
            <div class="agenda-body" :style="{ height: `${height}px` }">
                <div class="agenda-gutter">
                    <span v-for="hour in hours" :key="hour" class="agenda-hour tabular" :style="{ top: `${((hour - OPENS) / 60) * HOUR}px` }">{{ clock(hour) }}</span>
                </div>
                <div v-for="column in columns" :key="column.employee.id" class="agenda-column" @click.self="slotClick($event, column.employee.id)">
                    <div v-for="hour in hours" :key="hour" class="agenda-rule" :style="{ top: `${((hour - OPENS) / 60) * HOUR}px` }"></div>
                    <button
                        v-for="block in column.blocks"
                        :key="block.id"
                        type="button"
                        class="agenda-block"
                        :class="[`is-${block.status}`, { 'is-selected': selected && selected.id === block.id }]"
                        :style="place(block)"
                        @click.stop="pick(block)"
                    >
                        <span class="agenda-block-time tabular">{{ range(block) }}</span>
                        <span class="agenda-block-client">{{ block.client }}</span>
                        <span class="agenda-block-service">{{ block.service }}</span>
                    </button>
                </div>
            </div>
        </div>

        <aside v-if="creating" class="agenda-panel" aria-label="Nueva reserva">
            <h2 class="h5">Nueva reserva</h2>
            <form class="row g-3" @submit.prevent="create">
                <div class="col-md-3">
                    <label class="form-label" for="r-date">Día</label>
                    <input id="r-date" v-model="form.date" class="form-control tabular" type="date" required>
                </div>
                <div class="col-md-2">
                    <label class="form-label" for="r-time">Hora</label>
                    <input id="r-time" v-model="form.time" class="form-control tabular" type="time" step="900" required>
                </div>
                <div class="col-md-4">
                    <label class="form-label" for="r-employee">Barbero</label>
                    <select id="r-employee" v-model="form.employee_id" class="form-select" required>
                        <option value="" disabled>Elegí uno</option>
                        <option v-for="employee in agenda.employees" :key="employee.id" :value="employee.id">{{ employee.name }}</option>
                    </select>
                </div>
                <div class="col-md-4">
                    <label class="form-label" for="r-client">Cliente</label>
                    <select id="r-client" v-model="form.client_id" class="form-select" required>
                        <option value="" disabled>Elegí uno</option>
                        <option v-for="client in agenda.clients" :key="client.id" :value="client.id">{{ client.name }}</option>
                    </select>
                </div>
                <div class="col-md-4">
                    <label class="form-label" for="r-service">Servicio</label>
                    <select id="r-service" v-model="form.service_id" class="form-select" required>
                        <option value="" disabled>Elegí uno</option>
                        <option v-for="service in agenda.services" :key="service.id" :value="service.id">{{ service.name }}</option>
                    </select>
                </div>
                <div class="col-12 d-flex gap-2 align-items-center">
                    <button class="btn btn-primary" type="submit" :disabled="busy">Reservar</button>
                    <button class="btn btn-outline-secondary" type="button" @click="creating = false">Cerrar</button>
                    <span v-if="error" class="text-danger" role="alert">{{ error }}</span>
                </div>
            </form>
        </aside>

        <aside v-if="selected" class="agenda-panel" aria-label="Reserva">
            <h2 class="h5">{{ selected.client }} <span class="chip" :class="`chip-${selected.status}`">{{ statusLabel[selected.status] }}</span></h2>
            <p class="text-body-secondary tabular">{{ selected.service }} &middot; {{ range(selected) }} &middot; {{ agenda.date }}</p>
            <template v-if="selected.status === 'pending'">
                <form v-if="agenda.can.update" class="row g-3" @submit.prevent="reschedule">
                    <div class="col-md-3">
                        <label class="form-label" for="m-date">Mover a</label>
                        <input id="m-date" v-model="move.date" class="form-control tabular" type="date" required>
                    </div>
                    <div class="col-md-2">
                        <label class="form-label" for="m-time">Hora</label>
                        <input id="m-time" v-model="move.time" class="form-control tabular" type="time" step="900" required>
                    </div>
                    <div class="col-md-4">
                        <label class="form-label" for="m-employee">Barbero</label>
                        <select id="m-employee" v-model="move.employee_id" class="form-select">
                            <option v-for="employee in agenda.employees" :key="employee.id" :value="employee.id">{{ employee.name }}</option>
                        </select>
                    </div>
                    <div class="col-md-3 d-flex align-items-end">
                        <button class="btn btn-outline-secondary" type="submit" :disabled="busy">Reprogramar</button>
                    </div>
                </form>
                <div class="d-flex gap-3 align-items-center mt-3 flex-wrap">
                    <button v-if="agenda.can.update" class="btn btn-primary" type="button" :disabled="busy" @click="act('complete')">Completar</button>
                    <button v-if="agenda.can.invoice" class="btn btn-primary" type="button" :disabled="busy" @click="invoice">Facturar y completar</button>
                    <button v-if="agenda.can.update" class="btn btn-link link-grow text-danger" type="button" :disabled="busy" @click="act('cancel')">Cancelar reserva</button>
                    <span v-if="error" class="text-danger" role="alert">{{ error }}</span>
                </div>
            </template>
            <template v-else>
                <p class="text-body-secondary mb-0">Esta reserva ya está cerrada.</p>
                <div v-if="selected.billable && agenda.can.invoice" class="d-flex gap-3 align-items-center mt-3 flex-wrap">
                    <button class="btn btn-primary" type="button" :disabled="busy" @click="invoice">Facturar</button>
                    <span v-if="error" class="text-danger" role="alert">{{ error }}</span>
                </div>
            </template>
            <button class="btn btn-link link-grow px-0 mt-2" type="button" @click="selected = null">Cerrar</button>
        </aside>
    </section>
</template>
