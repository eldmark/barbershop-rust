// Amounts and times as the panel shows them: Spanish separators, two decimals, tabular in CSS (.tabular).
export const money = (value) =>
    new Intl.NumberFormat('es-GT', { minimumFractionDigits: 2, maximumFractionDigits: 2 }).format(Number(value ?? 0));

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
