<script setup>
import axios from "axios";
import { onMounted, reactive, ref } from "vue";

const props = defineProps({
    id: { type: Number, required: true },
    path: { type: String, required: true },
});

const loading = ref(true);
const saving = ref(false);
const user = reactive({ name: null, email: null, active: true, role_ids: [], password: "", password_confirmation: "" });
const changePassword = ref(false);
const roles = ref([]);
const errors = ref({});

onMounted(async () => {
    try {
        const { data } = await axios.get(`${props.path}/${props.id}/detail`, { headers: { Accept: "application/json" } });
        Object.assign(user, data.user);
        roles.value = data.roles;
    } catch (error) {
        alert(error.response?.data?.message ?? error.message);
    } finally {
        loading.value = false;
    }
});

async function save() {
    saving.value = true;
    errors.value = {};
    const body = { ...user, change_password: changePassword.value };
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
                    <input id="name" type="text" :class="['form-control', { 'is-invalid': errors.name }]" v-model="user.name" />
                    <div v-if="errors.name" class="invalid-feedback">{{ errors.name[0] }}</div>
                </div>
                <div class="form-group mb-2">
                    <label for="email">Email</label>
                    <input id="email" type="email" autocomplete="off" :class="['form-control', { 'is-invalid': errors.email }]" v-model="user.email" />
                    <div v-if="errors.email" class="invalid-feedback">{{ errors.email[0] }}</div>
                </div>
                <div class="form-group mb-2">
                    <label for="roles">Roles</label>
                    <select id="roles" multiple :class="['form-control', { 'is-invalid': errors.role_ids }]" v-model="user.role_ids">
                        <option v-for="role in roles" :key="role.id" :value="role.id">{{ role.name }}</option>
                    </select>
                    <div v-if="errors.role_ids" class="invalid-feedback">{{ errors.role_ids[0] }}</div>
                </div>
                <div class="form-check mb-2">
                    <input id="active" type="checkbox" :class="['form-check-input', { 'is-invalid': errors.active }]" v-model="user.active" />
                    <label class="form-check-label" for="active">Activo</label>
                    <div v-if="errors.active" class="invalid-feedback">{{ errors.active[0] }}</div>
                </div>
                <div v-if="id" class="form-check mb-2">
                    <input id="change-password" type="checkbox" class="form-check-input" v-model="changePassword" />
                    <label class="form-check-label" for="change-password">Cambiar password</label>
                </div>
                <div v-if="changePassword || !id" class="row">
                    <div class="col-sm-6">
                        <label for="password">Password</label>
                        <input id="password" type="password" autocomplete="new-password" :class="['form-control', { 'is-invalid': errors.password }]" v-model="user.password" />
                        <div v-if="errors.password" class="invalid-feedback">{{ errors.password[0] }}</div>
                    </div>
                    <div class="col-sm-6">
                        <label for="password-confirmation">Repetir Password</label>
                        <input id="password-confirmation" type="password" autocomplete="new-password" class="form-control" v-model="user.password_confirmation" />
                    </div>
                </div>
            </div>
            <div class="card-footer">
                <button class="btn btn-primary" @click="save" :disabled="saving">Guardar</button>
            </div>
        </template>
    </div>
</template>
