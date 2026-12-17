<script setup>
import axios from "axios";
import { onMounted, reactive, ref } from "vue";

const props = defineProps({ path: { type: String, default: "/profile" } });

const loading = ref(true);
const saving = ref(false);
const user = reactive({ name: null, email: null, current_password: "", password: "", password_confirmation: "" });
const changePassword = ref(false);
const errors = ref({});

onMounted(async () => {
    try {
        const { data } = await axios.get(`${props.path}/detail`, { headers: { Accept: "application/json" } });
        Object.assign(user, data);
    } catch (error) {
        alert(error.response?.data?.message ?? error.message);
    } finally {
        loading.value = false;
    }
});

async function save() {
    saving.value = true;
    errors.value = {};
    try {
        await axios.post(props.path, { ...user, change_password: changePassword.value }, { headers: { Accept: "application/json" } });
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
                    <input id="email" type="email" :class="['form-control', { 'is-invalid': errors.email }]" v-model="user.email" />
                    <div v-if="errors.email" class="invalid-feedback">{{ errors.email[0] }}</div>
                </div>
                <div class="form-check mb-2">
                    <input id="change-password" type="checkbox" class="form-check-input" v-model="changePassword" />
                    <label class="form-check-label" for="change-password">Cambiar password</label>
                </div>
                <div v-if="changePassword" class="row">
                    <div class="col-sm-4">
                        <label for="current-password">Password actual</label>
                        <input id="current-password" type="password" autocomplete="current-password" :class="['form-control', { 'is-invalid': errors.current_password }]" v-model="user.current_password" />
                        <div v-if="errors.current_password" class="invalid-feedback">{{ errors.current_password[0] }}</div>
                    </div>
                    <div class="col-sm-4">
                        <label for="password">Password</label>
                        <input id="password" type="password" autocomplete="new-password" :class="['form-control', { 'is-invalid': errors.password }]" v-model="user.password" />
                        <div v-if="errors.password" class="invalid-feedback">{{ errors.password[0] }}</div>
                    </div>
                    <div class="col-sm-4">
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
