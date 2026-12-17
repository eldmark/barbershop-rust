<script setup>
import { computed } from "vue";

const props = defineProps({ module: { type: Object, required: true } });

const border = computed(() => {
    const all = props.module.modulepermissions.length;
    const selected = props.module.modulepermissions.filter((permission) => permission.enabled).length;
    if (selected === all) return "border-success";
    if (selected === 0) return "border-danger";
    return "border-warning";
});

function set(enabled) {
    props.module.modulepermissions.forEach((permission) => {
        permission.enabled = enabled;
    });
}
</script>

<template>
    <div class="card mb-1" :class="border">
        <div class="card-header d-flex flex-wrap align-items-center justify-content-between gap-2">
            <span>{{ module.description }}</span>
            <div class="d-flex gap-1">
                <button type="button" class="btn btn-sm" aria-label="Quitar todos los permisos" @click="set(false)">
                    <i class="fa-regular fa-square text-danger" aria-hidden="true"></i>
                </button>
                <button type="button" class="btn btn-sm" aria-label="Seleccionar todos los permisos" @click="set(true)">
                    <i class="fa-regular fa-square-check text-success" aria-hidden="true"></i>
                </button>
                <button
                    type="button"
                    class="btn btn-sm"
                    aria-label="Mostrar u ocultar permisos"
                    data-bs-toggle="collapse"
                    :data-bs-target="'#collapse-' + module.name.replaceAll('.', '-')"
                >
                    <i class="fas fa-minus" aria-hidden="true"></i>
                </button>
            </div>
        </div>
        <div class="card-body collapse" :id="'collapse-' + module.name.replaceAll('.', '-')">
            <div class="form-check" v-for="permission in module.modulepermissions" :key="permission.name">
                <input :id="permission.name" class="form-check-input" type="checkbox" v-model="permission.enabled" />
                <label :for="permission.name" class="form-check-label">{{ permission.description }}</label>
            </div>
        </div>
    </div>
</template>
