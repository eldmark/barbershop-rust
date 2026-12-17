<script setup>
import axios from "axios";
import { onMounted, reactive, ref } from "vue";
import RoleModule from "./RoleModule.vue";

const props = defineProps({
    id: { type: Number, required: true },
    path: { type: String, required: true },
    userpath: { type: String, required: true },
});

const loading = ref(true);
const saving = ref(false);
const role = reactive({ name: null, description: null });
const modules = ref([]);
const users = ref([]);
const errors = ref({});

onMounted(async () => {
    try {
        const { data } = await axios.get(`${props.path}/${props.id}/detail`, { headers: { Accept: "application/json" } });
        Object.assign(role, data.role);
        modules.value = data.modules;
        users.value = data.users;
    } catch (error) {
        alert(error.response?.data?.message ?? error.message);
    } finally {
        loading.value = false;
    }
});

function setAll(enabled) {
    modules.value.forEach((module) => module.modulepermissions.forEach((permission) => (permission.enabled = enabled)));
}

async function save() {
    saving.value = true;
    errors.value = {};
    const permissions = modules.value.flatMap((module) =>
        module.modulepermissions.filter((permission) => permission.enabled).map((permission) => permission.name),
    );
    const body = { name: role.name, description: role.description, permissions };
    try {
        if (props.id) {
            await axios.patch(`${props.path}/${props.id}`, body, { headers: { Accept: "application/json" } });
        } else {
            await axios.post(props.path, body, { headers: { Accept: "application/json" } });
        }
        window.location = props.path;
    } catch (error) {
        saving.value = false;
        if (error.response?.status === 422) {
            errors.value = error.response.data.errors ?? {};
        } else {
            alert(error.response?.data?.message ?? error.message);
        }
    }
}
</script>

<template>
    <div class="card">
        <div v-if="loading" class="text-center">
            <div class="card-body"><i class="fas fa-spinner fa-spin fa-2x"></i></div>
        </div>
        <template v-else>
            <div class="card-body">
                <div class="form-group mb-2">
                    <label for="name">Nombre</label>
                    <input id="name" type="text" :class="['form-control', { 'is-invalid': errors.name }]" v-model="role.name" />
                    <div v-if="errors.name" class="invalid-feedback">{{ errors.name[0] }}</div>
                </div>
                <div class="form-group mb-2">
                    <label for="description">Descripción</label>
                    <input id="description" type="text" :class="['form-control', { 'is-invalid': errors.description }]" v-model="role.description" />
                    <div v-if="errors.description" class="invalid-feedback">{{ errors.description[0] }}</div>
                </div>
                <div class="d-flex align-items-center justify-content-between mt-3 mb-1">
                    <h5>Permisos</h5>
                    <div class="btn-group btn-group-sm" role="group" aria-label="Seleccionar permisos">
                        <button type="button" class="btn btn-outline-success" @click="setAll(true)">
                            <i class="fa-regular fa-square-check text-success"></i>
                        </button>
                        <button type="button" class="btn btn-outline-danger" @click="setAll(false)">
                            <i class="fa-regular fa-square text-danger"></i>
                        </button>
                    </div>
                </div>
                <div v-if="errors.permissions" class="text-danger mb-2">{{ errors.permissions[0] }}</div>
                <div class="row">
                    <div v-for="module in modules" :key="module.name" class="col-sm-4">
                        <RoleModule :module="module" />
                    </div>
                </div>
                <div class="row mt-3" v-if="users.length">
                    <h5>Usuarios con este rol</h5>
                    <div class="col-6 col-sm-2" v-for="user in users" :key="user.id">
                        <div class="card">
                            <div class="card-body pt-1 pb-1">
                                <a :href="userpath + '/' + user.id + '/edit'" target="_blank">{{ user.name }}</a>
                            </div>
                        </div>
                    </div>
                </div>
            </div>
            <div class="card-footer">
                <button class="btn btn-primary" @click="save" :disabled="saving">Guardar</button>
            </div>
        </template>
    </div>
</template>
