// Pure helpers of the portal pages, kept out of the components so they test without a DOM.
// Dates are `YYYY-MM-DD` strings handled in UTC: the day never shifts with the browser's timezone.

const WEEKDAYS = ['dom', 'lun', 'mar', 'mié', 'jue', 'vie', 'sáb'];
const MONTHS = ['ene', 'feb', 'mar', 'abr', 'may', 'jun', 'jul', 'ago', 'sep', 'oct', 'nov', 'dic'];

const toDate = (iso) => {
    const [year, month, day] = iso.split('-').map(Number);

    return new Date(Date.UTC(year, month - 1, day));
};
const toIso = (date) => date.toISOString().slice(0, 10);

/** The index to focus after `key` in a grid of `count` cells with `columns` per row, or null if the key is not for the grid. */
export function moveFocus(key, index, count, columns) {
    const last = count - 1;
    switch (key) {
        case 'ArrowRight':
            return Math.min(index + 1, last);
        case 'ArrowLeft':
            return Math.max(index - 1, 0);
        case 'ArrowDown':
            return index + columns <= last ? index + columns : index;
        case 'ArrowUp':
            return index - columns >= 0 ? index - columns : index;
        case 'Home':
            return 0;
        case 'End':
            return last;
        default:
            return null;
    }
}

/** The first `count` bookable days: open weekdays (1 is Monday) from `hours.today` to `hours.last`. */
export function openDays(hours, count) {
    const days = [];
    const last = toDate(hours.last);
    for (let day = toDate(hours.today); day <= last && days.length < count; day.setUTCDate(day.getUTCDate() + 1)) {
        if (hours.days.includes(day.getUTCDay() || 7)) {
            days.push(toIso(day));
        }
    }

    return days;
}

export const firstOpenDay = (hours) => openDays(hours, 1)[0] ?? null;

export function formatDay(iso) {
    const date = toDate(iso);

    return `${WEEKDAYS[date.getUTCDay()]} ${date.getUTCDate()} ${MONTHS[date.getUTCMonth()]}`;
}

export const formatMoney = (amount) => `Q${Number(amount).toFixed(2)}`;
