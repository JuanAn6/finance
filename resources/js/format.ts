const currency = new Intl.NumberFormat('es-ES', { style: 'currency', currency: 'EUR', useGrouping: 'always' });

export function formatMoney(amount: string) {
    return currency.format(Number(amount));
}

/** Expects a calendar date such as `2026-12-01`. */
export function formatDate(date: string) {
    return date.slice(0, 10).split('-').reverse().join('/');
}

const shortMonth = new Intl.DateTimeFormat('es-ES', { month: 'short', timeZone: 'UTC' });
const longMonth = new Intl.DateTimeFormat('es-ES', { month: 'long', year: 'numeric', timeZone: 'UTC' });

/** Expects any calendar date of the month, such as `2026-12-01`. */
export function formatMonth(date: string, style: 'short' | 'long') {
    return (style === 'short' ? shortMonth : longMonth).format(new Date(date));
}

/** The user's current date, as date fields expect it: `2026-12-31`. */
export function today() {
    return new Date().toLocaleDateString('sv-SE');
}
