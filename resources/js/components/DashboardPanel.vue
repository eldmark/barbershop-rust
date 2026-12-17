<script setup>
import { computed } from 'vue';
import { money } from '../format';

const props = defineProps({ board: { type: Object, required: true } });

// One series, one hue: oxide on paper passes the dataviz validator (L, chroma and 3:1 contrast on #f8f7f5).
const W = 640;
const H = 180;
const PAD = { top: 12, right: 8, bottom: 26, left: 8 };
const days = computed(() => props.board.revenue_days);
const peak = computed(() => Math.max(1, ...days.value.map((day) => Number(day.total))));
const slot = computed(() => (W - PAD.left - PAD.right) / days.value.length);
const bars = computed(() =>
    days.value.map((day, index) => {
        const value = Number(day.total);
        const height = (value / peak.value) * (H - PAD.top - PAD.bottom);
        return {
            ...day,
            x: PAD.left + index * slot.value + 3,
            width: slot.value - 6,
            y: H - PAD.bottom - height,
            height,
            label: day.date.slice(8),
        };
    }),
);
const weekTotal = computed(() => days.value.slice(-7).reduce((sum, day) => sum + Number(day.total), 0));

const widest = (list) => Math.max(1, ...list.map((entry) => entry.units));
</script>

<template>
    <section class="dashboard">
        <div class="kpis">
            <div class="kpi">
                <p class="kpi-label">Ingresos de hoy</p>
                <p class="kpi-value tabular">{{ money(board.revenue_today) }}</p>
                <p class="kpi-note">{{ board.sales_today }} ventas</p>
            </div>
            <div class="kpi">
                <p class="kpi-label">Reservas de hoy</p>
                <p class="kpi-value tabular">{{ board.reservations_today }}</p>
                <p class="kpi-note">{{ board.pending_today }} pendientes</p>
            </div>
            <div class="kpi">
                <p class="kpi-label">Productos con poco stock</p>
                <p class="kpi-value tabular">{{ board.low_stock_count }}</p>
                <p class="kpi-note">{{ board.low_stock_threshold }} unidades o menos</p>
            </div>
            <div class="kpi">
                <p class="kpi-label">Últimos 7 días</p>
                <p class="kpi-value tabular">{{ money(weekTotal) }}</p>
                <p class="kpi-note">ingresos</p>
            </div>
        </div>

        <figure class="chart">
            <figcaption class="chart-title">Ingresos por día, últimas dos semanas</figcaption>
            <svg :viewBox="`0 0 ${W} ${H}`" role="img" :aria-label="`Ingresos diarios; hoy ${money(board.revenue_today)}`" class="chart-svg">
                <line :x1="PAD.left" :x2="W - PAD.right" :y1="H - PAD.bottom" :y2="H - PAD.bottom" class="chart-axis" />
                <g v-for="bar in bars" :key="bar.date">
                    <path
                        v-if="bar.height > 0"
                        :d="`M${bar.x},${bar.y + bar.height} V${bar.y + 4} Q${bar.x},${bar.y} ${bar.x + 4},${bar.y} H${bar.x + bar.width - 4} Q${bar.x + bar.width},${bar.y} ${bar.x + bar.width},${bar.y + 4} V${bar.y + bar.height} Z`"
                        class="chart-bar"
                    ><title>{{ bar.date }}: {{ money(bar.total) }}</title></path>
                    <text :x="bar.x + bar.width / 2" :y="H - 8" text-anchor="middle" class="chart-tick">{{ bar.label }}</text>
                </g>
            </svg>
            <table class="visually-hidden">
                <caption>Ingresos por día</caption>
                <tbody>
                    <tr v-for="day in days" :key="day.date"><th scope="row">{{ day.date }}</th><td>{{ money(day.total) }}</td></tr>
                </tbody>
            </table>
        </figure>

        <div class="dashboard-lists">
            <section>
                <h2 class="h6">Más vendidos (30 días)</h2>
                <ol v-if="board.top_products.length" class="rank">
                    <li v-for="entry in board.top_products" :key="entry.name">
                        <span class="rank-name">{{ entry.name }}</span>
                        <span class="rank-bar"><span :style="{ width: `${(entry.units / widest(board.top_products)) * 100}%` }"></span></span>
                        <span class="rank-units tabular">{{ entry.units }}</span>
                    </li>
                </ol>
                <p v-else class="text-body-secondary">Sin ventas de productos.</p>
            </section>
            <section>
                <h2 class="h6">Servicios más pedidos (30 días)</h2>
                <ol v-if="board.top_services.length" class="rank">
                    <li v-for="entry in board.top_services" :key="entry.name">
                        <span class="rank-name">{{ entry.name }}</span>
                        <span class="rank-bar"><span :style="{ width: `${(entry.units / widest(board.top_services)) * 100}%` }"></span></span>
                        <span class="rank-units tabular">{{ entry.units }}</span>
                    </li>
                </ol>
                <p v-else class="text-body-secondary">Sin servicios vendidos.</p>
            </section>
            <section>
                <h2 class="h6">Para reabastecer</h2>
                <ul v-if="board.low_stock.length" class="restock-list">
                    <li v-for="product in board.low_stock" :key="product.name">
                        <span>{{ product.name }}</span>
                        <span class="tabular" :class="{ 'text-danger': product.stock === 0 }">{{ product.stock }}</span>
                    </li>
                </ul>
                <p v-else class="text-body-secondary">Todo en existencia.</p>
            </section>
        </div>
    </section>
</template>
