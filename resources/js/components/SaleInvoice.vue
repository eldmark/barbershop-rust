<script setup>
import { ref } from 'vue';
import axios from 'axios';
import { money, problem } from '../format';

const props = defineProps({
    invoice: { type: Object, required: true },
    csrf: { type: String, required: true },
});

const { sale, products, services } = props.invoice.view;
const print = () => window.print();
const error = ref('');
const busy = ref(false);

async function voidSale() {
    if (!window.confirm('¿Anular esta venta? Los productos vuelven a las existencias.')) return;
    busy.value = true;
    error.value = '';
    try {
        await axios.delete(`/operation/sales/${sale.id}`, { headers: { 'X-CSRF-TOKEN': props.csrf, Accept: 'application/json' } });
        window.location.href = '/operation/sales';
    } catch (failure) {
        error.value = problem(failure);
        busy.value = false;
    }
}
</script>

<template>
    <article class="invoice">
        <header class="invoice-head">
            <div>
                <p class="kpi-label mb-1">Factura</p>
                <h2 class="kpi-value tabular">N.º {{ sale.id }}</h2>
            </div>
            <span v-if="sale.voided" class="chip chip-cancelled">Anulada</span>
        </header>
        <dl class="invoice-meta">
            <div><dt>Fecha</dt><dd class="tabular">{{ sale.date }}</dd></div>
            <div><dt>Cliente</dt><dd>{{ sale.client }}<br><span class="text-body-secondary">{{ sale.client_email }}</span></dd></div>
            <div><dt>Atendió</dt><dd>{{ sale.employee }}</dd></div>
            <div v-if="sale.reservation_id"><dt>Reserva</dt><dd class="tabular">N.º {{ sale.reservation_id }}</dd></div>
        </dl>

        <table class="table">
            <thead>
                <tr>
                    <th scope="col">Concepto</th>
                    <th scope="col" class="text-end">Cantidad</th>
                    <th scope="col" class="text-end">Precio</th>
                    <th scope="col" class="text-end">Subtotal</th>
                </tr>
            </thead>
            <tbody>
                <tr v-for="(line, index) in services" :key="`s${index}`">
                    <td>{{ line.name }} <span class="text-body-secondary">servicio</span></td>
                    <td class="text-end tabular">{{ line.quantity }}</td>
                    <td class="text-end tabular">{{ money(line.unit_price) }}</td>
                    <td class="text-end tabular">{{ money(line.subtotal) }}</td>
                </tr>
                <tr v-for="(line, index) in products" :key="`p${index}`">
                    <td>{{ line.name }}</td>
                    <td class="text-end tabular">{{ line.quantity }}</td>
                    <td class="text-end tabular">{{ money(line.unit_price) }}</td>
                    <td class="text-end tabular">{{ money(line.subtotal) }}</td>
                </tr>
            </tbody>
            <tfoot>
                <tr>
                    <th colspan="3" class="text-end" scope="row">Total</th>
                    <td class="text-end kpi-value tabular">{{ money(sale.total) }}</td>
                </tr>
            </tfoot>
        </table>

        <div class="d-flex gap-3 align-items-center no-print">
            <a href="/operation/sales" class="btn btn-outline-secondary">Volver a ventas</a>
            <button class="btn btn-outline-secondary" type="button" @click="print">Imprimir</button>
            <span class="flex-grow-1"></span>
            <span v-if="error" class="text-danger" role="alert">{{ error }}</span>
            <button v-if="invoice.can_void && !sale.voided" class="btn btn-link link-grow text-danger" type="button" :disabled="busy" @click="voidSale">Anular venta</button>
        </div>
    </article>
</template>
