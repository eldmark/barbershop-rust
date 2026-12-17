<script setup>
import axios from 'axios';
import { computed, ref, watch } from 'vue';
import { firstOpenDay, formatDay, formatMoney, moveFocus, openDays } from './lib.js';

const props = defineProps({
    services: { type: Array, required: true },
    hours: { type: Object, required: true },
    reschedule: { type: Number, default: null },
    csrf: { type: String, required: true },
});

const headers = { Accept: 'application/json', 'X-CSRF-TOKEN': props.csrf };
const requested = Number(new URLSearchParams(window.location.search).get('servicio'));

const serviceId = ref(props.reschedule ? props.services[0]?.id : props.services.find((service) => service.id === requested)?.id ?? null);
const date = ref(firstOpenDay(props.hours));
const grid = ref(null);
const chosen = ref(null);
const loading = ref(false);
const busy = ref(false);
const error = ref('');
const rover = ref({});

const service = computed(() => props.services.find((candidate) => candidate.id === serviceId.value));
const days = computed(() => openDays(props.hours, 6));
const barber = computed(() => grid.value?.employees.find((candidate) => candidate.id === chosen.value?.employeeId));
const nobodyFree = computed(() => grid.value?.employees.every((candidate) => candidate.slots.length === 0));
const ready = computed(() => Boolean(service.value && date.value && chosen.value));

let latest = 0;
async function load() {
    chosen.value = null;
    rover.value = {};
    if (!serviceId.value || !date.value) {
        return;
    }
    const ticket = ++latest;
    const params = { service: serviceId.value, date: date.value };
    if (props.reschedule) {
        params.reschedule = props.reschedule;
    }
    loading.value = true;
    try {
        const { data } = await axios.get('/reservar/horarios', { params });
        if (ticket === latest) {
            grid.value = data;
        }
    } catch {
        if (ticket === latest) {
            grid.value = null;
            error.value = 'No pudimos cargar los horarios. Intenta de nuevo.';
        }
    } finally {
        if (ticket === latest) {
            loading.value = false;
        }
    }
}

watch(serviceId, () => {
    error.value = '';
    load();
}, { immediate: true });

function chooseDay(day) {
    if (day && day !== date.value) {
        date.value = day;
        error.value = '';
        load();
    }
}

const isChosen = (employeeId, time) => chosen.value?.employeeId === employeeId && chosen.value?.time === time;

function choose(employeeId, time) {
    chosen.value = { employeeId, time };
    error.value = '';
}

// One tab stop per barber: the chosen slot, else the one the arrows last reached, else the first.
function tabStop(employee, index) {
    const current = chosen.value?.employeeId === employee.id ? employee.slots.indexOf(chosen.value.time) : rover.value[employee.id] ?? 0;

    return (current < 0 ? 0 : current) === index ? 0 : -1;
}

function columnsOf(group) {
    const buttons = [...group.querySelectorAll('button')];
    const row = buttons.filter((button) => button.offsetTop === buttons[0].offsetTop).length;

    return Math.max(row, 1);
}

function onKey(event, employee, index) {
    const group = event.currentTarget.parentElement;
    const next = moveFocus(event.key, index, employee.slots.length, columnsOf(group));
    if (next === null) {
        return;
    }
    event.preventDefault();
    rover.value = { ...rover.value, [employee.id]: next };
    choose(employee.id, employee.slots[next]);
    group.querySelectorAll('button')[next].focus();
}

const messages = {
    409: 'Ese horario se acaba de ocupar. Elige otro.',
    422: 'Esa hora ya no es válida. Elige otra.',
    404: 'No encontramos el servicio o el barbero. Recarga la página.',
    419: 'Tu sesión venció. Recarga la página.',
    401: 'Tu sesión venció. Entra de nuevo.',
};

async function submit() {
    if (!ready.value || busy.value) {
        return;
    }
    busy.value = true;
    error.value = '';
    const slot = { employee_id: chosen.value.employeeId, date: date.value, time: chosen.value.time };
    try {
        const { data } = props.reschedule
            ? await axios.post(`/mis-reservas/${props.reschedule}/reprogramar`, slot, { headers })
            : await axios.post('/reservar', { service_id: serviceId.value, ...slot }, { headers });
        window.location.assign(data.redirect);
    } catch (failure) {
        error.value = messages[failure.response?.status] ?? 'No pudimos guardar la reserva. Intenta de nuevo.';
        if (failure.response?.status === 409 || failure.response?.status === 422) {
            await load();
        }
    } finally {
        busy.value = false;
    }
}
</script>

<template>
    <div class="booking">
        <div class="booking-steps">
            <h1 class="p-title">{{ reschedule ? 'Reprogramar reserva' : 'Reservar' }}</h1>

            <section v-if="!reschedule" class="step" aria-labelledby="paso-1">
                <h2 id="paso-1"><span class="step-n">1</span> Servicio</h2>
                <fieldset class="board">
                    <legend class="visually-hidden">Elige un servicio</legend>
                    <label v-for="option in services" :key="option.id" class="board-row" :class="{ selected: option.id === serviceId }">
                        <input v-model="serviceId" class="visually-hidden" type="radio" name="service" :value="option.id">
                        <span class="board-name">{{ option.name }}</span>
                        <span class="board-minutes tabular">{{ option.minutes }} min</span>
                        <span class="board-price tabular">{{ formatMoney(option.price) }}</span>
                    </label>
                </fieldset>
            </section>

            <section v-if="serviceId" class="step" aria-labelledby="paso-2">
                <h2 id="paso-2"><span class="step-n">{{ reschedule ? 1 : 2 }}</span> Barbero y hora</h2>

                <div class="days" role="group" aria-label="Día">
                    <button v-for="day in days" :key="day" type="button" class="day" :data-day="day" :aria-pressed="day === date" @click="chooseDay(day)">
                        {{ formatDay(day) }}
                    </button>
                    <label class="day-other">
                        <span>Otro día</span>
                        <input type="date" :min="hours.today" :max="hours.last" :value="date" @change="chooseDay($event.target.value)">
                    </label>
                </div>

                <p v-if="loading" class="hint" aria-live="polite">Buscando horarios...</p>
                <p v-else-if="grid && !grid.open" class="hint">No atendemos ese día. Elige otro.</p>
                <p v-else-if="grid && nobodyFree" class="hint">Sin horarios libres ese día. Prueba con otro.</p>
                <template v-else-if="grid">
                    <div v-for="employee in grid.employees" :key="employee.id" class="barber">
                        <h3 class="barber-name">{{ employee.name }}</h3>
                        <div v-if="employee.slots.length" class="slots" role="radiogroup" :data-barber="employee.id" :aria-label="`Horarios de ${employee.name}`">
                            <button
                                v-for="(time, index) in employee.slots"
                                :key="time"
                                type="button"
                                role="radio"
                                class="slot tabular"
                                :class="{ chosen: isChosen(employee.id, time) }"
                                :data-time="time"
                                :aria-checked="isChosen(employee.id, time)"
                                :tabindex="tabStop(employee, index)"
                                @click="choose(employee.id, time)"
                                @keydown="onKey($event, employee, index)">
                                {{ time }}
                            </button>
                        </div>
                        <p v-else class="hint">Sin horarios.</p>
                    </div>
                </template>
            </section>
        </div>

        <aside class="summary" aria-label="Resumen">
            <h2><span class="step-n">{{ reschedule ? 2 : 3 }}</span> Confirmar</h2>
            <dl class="summary-list">
                <div><dt>Servicio</dt><dd>{{ service ? service.name : 'Sin elegir' }}</dd></div>
                <div><dt>Barbero</dt><dd>{{ barber ? barber.name : 'Sin elegir' }}</dd></div>
                <div><dt>Día</dt><dd class="tabular">{{ date && chosen ? formatDay(date) : 'Sin elegir' }}</dd></div>
                <div><dt>Hora</dt><dd class="tabular">{{ chosen ? chosen.time : 'Sin elegir' }}</dd></div>
                <div v-if="service"><dt>Duración</dt><dd class="tabular">{{ service.minutes }} min</dd></div>
                <div v-if="service" class="summary-total"><dt>Total</dt><dd class="tabular">{{ formatMoney(service.price) }}</dd></div>
            </dl>
            <p v-if="error" class="form-error" role="alert">{{ error }}</p>
            <form @submit.prevent="submit">
                <button class="p-cta" type="submit" :disabled="!ready || busy">{{ reschedule ? 'Confirmar cambio' : 'Confirmar reserva' }}</button>
            </form>
        </aside>
    </div>
</template>
