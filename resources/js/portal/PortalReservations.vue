<script setup>
import axios from 'axios';
import { ref } from 'vue';
import { formatDay, formatMoney } from './lib.js';

const props = defineProps({
    reservations: { type: Array, required: true },
    csrf: { type: String, required: true },
});

const rows = ref(props.reservations.map((reservation) => ({ ...reservation })));
const asking = ref(null);
const busy = ref(false);
const error = ref('');

const labels = { pending: 'Pendiente', completed: 'Completada', cancelled: 'Cancelada' };

async function cancel(row) {
    busy.value = true;
    error.value = '';
    try {
        await axios.post(`/mis-reservas/${row.id}/cancelar`, {}, { headers: { Accept: 'application/json', 'X-CSRF-TOKEN': props.csrf } });
        row.status = 'cancelled';
        row.editable = false;
    } catch (failure) {
        error.value = failure.response?.status === 409
            ? 'Esa reserva ya no se puede cancelar.'
            : 'No pudimos cancelar la reserva. Intenta de nuevo.';
    } finally {
        busy.value = false;
        asking.value = null;
    }
}
</script>

<template>
    <div class="mine">
        <header class="mine-head">
            <h1 class="p-title">Mis reservas</h1>
            <a class="link-grow" href="/reservar">Reservar</a>
        </header>

        <p v-if="error" class="form-error" role="alert">{{ error }}</p>

        <p v-if="!rows.length" class="p-empty">
            Todavía no tienes reservas. <a class="link-grow" href="/reservar">Elige un servicio y una hora.</a>
        </p>

        <ol v-else class="mine-list">
            <li v-for="row in rows" :key="row.id" class="mine-row">
                <div class="mine-when tabular">
                    <strong>{{ formatDay(row.date) }}</strong>
                    <span>{{ row.time }}</span>
                </div>
                <div class="mine-what">
                    <span class="mine-service">{{ row.service }}</span>
                    <span class="mine-meta">con {{ row.employee }} · {{ row.minutes }} min · <span class="tabular">{{ formatMoney(row.price) }}</span></span>
                </div>
                <span class="chip" :class="`chip-${row.status}`">{{ labels[row.status] ?? row.status }}</span>
                <div v-if="row.editable" class="mine-actions">
                    <template v-if="asking === row.id">
                        <span>¿Cancelar esta reserva?</span>
                        <button type="button" class="link-grow" data-action="confirm-cancel" :disabled="busy" @click="cancel(row)">Sí, cancelar</button>
                        <button type="button" class="link-grow" data-action="keep" @click="asking = null">No</button>
                    </template>
                    <template v-else>
                        <a class="link-grow" :href="`/mis-reservas/${row.id}/reprogramar`">Reprogramar</a>
                        <button type="button" class="link-grow" data-action="cancel" @click="asking = row.id">Cancelar</button>
                    </template>
                </div>
            </li>
        </ol>
    </div>
</template>
