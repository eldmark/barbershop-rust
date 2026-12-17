<script setup>
import { computed, reactive, ref } from 'vue';
import axios from 'axios';
import { money, problem } from '../format';

const props = defineProps({
    setup: { type: Object, required: true },
    csrf: { type: String, required: true },
});

const headers = { 'X-CSRF-TOKEN': props.csrf, Accept: 'application/json' };
const catalog = {
    product: new Map(props.setup.products.map((item) => [item.id, item])),
    service: new Map(props.setup.services.map((item) => [item.id, item])),
};

const sale = reactive({
    client_id: '',
    employee_id: props.setup.employees.some((employee) => employee.id === props.setup.me) ? props.setup.me : '',
    date: props.setup.today,
});
const lines = ref([]);
const error = ref('');
const busy = ref(false);

const add = (kind) => lines.value.push({ kind, id: '', quantity: 1 });
const remove = (index) => lines.value.splice(index, 1);
const item = (line) => catalog[line.kind].get(line.id);
const subtotal = (line) => (item(line) ? Number(item(line).price) * Number(line.quantity || 0) : 0);
const total = computed(() => lines.value.reduce((sum, line) => sum + subtotal(line), 0));

// Stock is checked as the user types; the server checks again and has the last word.
const shortage = (line) => {
    const found = line.kind === 'product' ? item(line) : null;
    return found && Number(line.quantity) > found.stock ? `Solo hay ${found.stock} en existencia.` : '';
};
const invalid = computed(
    () =>
        !lines.value.length ||
        lines.value.some((line) => !line.id || !(Number(line.quantity) >= 1) || shortage(line)) ||
        !sale.client_id ||
        !sale.employee_id,
);

const payload = () => {
    const pick = (kind) =>
        lines.value.filter((line) => line.kind === kind).map((line) => ({ id: Number(line.id), quantity: Number(line.quantity) }));

    return { ...sale, client_id: Number(sale.client_id), employee_id: Number(sale.employee_id), products: pick('product'), services: pick('service') };
};

async function submit() {
    error.value = '';
    busy.value = true;
    try {
        const { data } = await axios.post('/operation/sales', payload(), { headers });
        window.location.href = `/operation/sales/${data.id}`;
    } catch (failure) {
        error.value = problem(failure);
        busy.value = false;
    }
}
</script>

<template>
    <form class="sale-form" @submit.prevent="submit">
        <div class="row g-3">
            <div class="col-md-4">
                <label class="form-label" for="s-client">Cliente</label>
                <select id="s-client" v-model="sale.client_id" class="form-select" required>
                    <option value="" disabled>Elegí uno</option>
                    <option v-for="client in setup.clients" :key="client.id" :value="client.id">{{ client.name }}</option>
                </select>
            </div>
            <div class="col-md-4">
                <label class="form-label" for="s-employee">Atiende</label>
                <select id="s-employee" v-model="sale.employee_id" class="form-select" required>
                    <option value="" disabled>Elegí uno</option>
                    <option v-for="employee in setup.employees" :key="employee.id" :value="employee.id">{{ employee.name }}</option>
                </select>
            </div>
            <div class="col-md-4">
                <label class="form-label" for="s-date">Fecha</label>
                <input id="s-date" v-model="sale.date" class="form-control tabular" type="date" required>
            </div>
        </div>

        <table class="table sale-lines">
            <thead>
                <tr>
                    <th scope="col">Concepto</th>
                    <th scope="col" class="text-end">Cantidad</th>
                    <th scope="col" class="text-end">Precio</th>
                    <th scope="col" class="text-end">Subtotal</th>
                    <th scope="col"><span class="visually-hidden">Quitar</span></th>
                </tr>
            </thead>
            <tbody>
                <tr v-if="!lines.length">
                    <td colspan="5" class="text-body-secondary">Agregá productos o servicios.</td>
                </tr>
                <tr v-for="(line, index) in lines" :key="index">
                    <td>
                        <select v-model="line.id" class="form-select" :aria-label="line.kind === 'product' ? 'Producto' : 'Servicio'" required>
                            <option value="" disabled>{{ line.kind === 'product' ? 'Producto' : 'Servicio' }}</option>
                            <option v-for="[id, found] in catalog[line.kind]" :key="id" :value="id">
                                {{ found.name }}<template v-if="line.kind === 'product'"> ({{ found.stock }})</template>
                            </option>
                        </select>
                        <div v-if="shortage(line)" class="invalid-feedback d-block" role="alert">{{ shortage(line) }}</div>
                    </td>
                    <td class="text-end"><input v-model="line.quantity" class="form-control tabular text-end qty" type="number" min="1" step="1" aria-label="Cantidad"></td>
                    <td class="text-end tabular">{{ item(line) ? money(item(line).price) : '' }}</td>
                    <td class="text-end tabular">{{ money(subtotal(line)) }}</td>
                    <td class="text-end"><button class="btn btn-link link-grow text-danger p-0" type="button" @click="remove(index)">Quitar</button></td>
                </tr>
            </tbody>
            <tfoot>
                <tr>
                    <th colspan="3" class="text-end" scope="row">Total</th>
                    <td class="text-end kpi-value tabular" data-testid="total">{{ money(total) }}</td>
                    <td></td>
                </tr>
            </tfoot>
        </table>

        <div class="d-flex gap-3 align-items-center flex-wrap">
            <button class="btn btn-outline-secondary btn-sm" type="button" @click="add('product')">Agregar producto</button>
            <button class="btn btn-outline-secondary btn-sm" type="button" @click="add('service')">Agregar servicio</button>
            <span class="flex-grow-1"></span>
            <span v-if="error" class="text-danger" role="alert">{{ error }}</span>
            <a href="/operation/sales" class="btn btn-outline-secondary">Cancelar</a>
            <button class="btn btn-primary" type="submit" :disabled="busy || invalid">Registrar venta</button>
        </div>
    </form>
</template>
