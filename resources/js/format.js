// Amounts and times as the panel and the portal show them (tabular in CSS: .tabular).
// "Q 1,234.50": the one place amounts are formatted in JS (the Rust twin is `money::quetzales`).
// Fixed en-US separators keep the output the same in every browser and in tests.
const amount = new Intl.NumberFormat('en-US', { minimumFractionDigits: 2, maximumFractionDigits: 2 });
export const money = (value) => {
    const number = Number(value ?? 0);

    return `${number < 0 ? '-' : ''}Q ${amount.format(Math.abs(number))}`;
};

export const minutesOf = (time) => {
    const [hour, minute] = String(time).split(':').map(Number);
    return hour * 60 + (minute || 0);
};

export const clock = (minutes) =>
    `${String(Math.floor(minutes / 60)).padStart(2, '0')}:${String(minutes % 60).padStart(2, '0')}`;

export const statusLabel = { pending: 'Pendiente', completed: 'Completada', cancelled: 'Cancelada' };

// The server answers `{ message }` for a rule that refused (409, 404, 422).
export const problem = (failure, fallback = 'No se pudo completar la acción.') =>
    failure.response?.data?.message ?? fallback;
