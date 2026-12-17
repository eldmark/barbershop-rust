import 'bootstrap';
import '@fortawesome/fontawesome-free/css/all.css';
import { library } from '@fortawesome/fontawesome-svg-core';
import { fas } from '@fortawesome/free-solid-svg-icons';
import { createApp } from 'vue';
import CsgtSidebar from '@csgt/sidebar/vue';
import messages from './lang/es';

// Published by `laravel crud:publish` and `laravel admin:publish` (scripts/setup.sh); commit them.
import CrudForm from './vendor/csgt-crud/CrudForm.vue';
import CrudIndex from './vendor/csgt-crud/CrudIndex.vue';
import Profile from './vendor/csgt-admin/Profile.vue';
import RolesEdit from './vendor/csgt-admin/RolesEdit.vue';
import UsersEdit from './vendor/csgt-admin/UsersEdit.vue';
import RestockForm from './components/RestockForm.vue';
import ReservationsAgenda from './components/ReservationsAgenda.vue';
import SaleForm from './components/SaleForm.vue';
import SaleInvoice from './components/SaleInvoice.vue';
import DashboardPanel from './components/DashboardPanel.vue';

// The client portal's own pages (no sidebar).
import PortalBooking from './portal/PortalBooking.vue';
import PortalReservations from './portal/PortalReservations.vue';

// The listing draws its icons from the library.
library.add(fas);

const app = createApp({});

// Registers csgt-layout, csgt-menu, csgt-account-menu, sidebar-search and the auth screens (csgt-login, ...).
app.use(CsgtSidebar, { messages });

app.component('crud-index', CrudIndex);
app.component('crud-form', CrudForm);
app.component('admin-users-edit', UsersEdit);
app.component('admin-roles-edit', RolesEdit);
app.component('admin-profile', Profile);
app.component('restock-form', RestockForm);
app.component('reservations-agenda', ReservationsAgenda);
app.component('sale-form', SaleForm);
app.component('sale-invoice', SaleInvoice);
app.component('dashboard-panel', DashboardPanel);
app.component('portal-booking', PortalBooking);
app.component('portal-reservations', PortalReservations);
// Register your own page components here, e.g. app.component('orders-index', OrdersIndex);

const root = document.getElementById('app');
if (root) {
    app.mount(root);
}
