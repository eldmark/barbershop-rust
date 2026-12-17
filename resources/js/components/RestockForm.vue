<script setup>
import { ref } from 'vue';
import axios from 'axios';

const props = defineProps({
    product: { type: Object, required: true },
    csrf: { type: String, required: true },
    returnUrl: { type: String, default: '/inventory/products' },
});

const quantity = ref(1);
const stock = ref(props.product.stock);
const error = ref('');
const done = ref(false);
const saving = ref(false);

async function submit() {
    error.value = '';
    saving.value = true;
    try {
        const { data } = await axios.post(`/inventory/products/${props.product.id}/restock`, { quantity: Number(quantity.value) }, {
            headers: { 'X-CSRF-TOKEN': props.csrf, Accept: 'application/json' },
        });
        stock.value = data.stock;
        done.value = true;
    } catch (failure) {
        const body = failure.response?.data;
        error.value = body?.message ?? 'No se pudo reabastecer.';
    } finally {
        saving.value = false;
    }
}
</script>

<template>
    <section class="restock">
        <p class="restock-name">{{ product.name }}</p>
        <p class="restock-stock"><span class="kpi-number num">{{ stock }}</span> <span class="text-body-secondary">unidades en existencia</span></p>
        <form class="restock-form" @submit.prevent="submit">
            <label for="quantity" class="form-label">Unidades que entran</label>
            <input id="quantity" v-model="quantity" type="number" min="1" step="1" class="form-control num" required>
            <p v-if="error" class="invalid-feedback d-block" role="alert">{{ error }}</p>
            <p v-if="done" class="text-success" role="status">Existencias actualizadas.</p>
            <div class="d-flex gap-2 mt-3">
                <button type="submit" class="btn btn-primary" :disabled="saving">Reabastecer</button>
                <a :href="returnUrl" class="btn btn-outline-secondary">Volver a productos</a>
            </div>
        </form>
    </section>
</template>
