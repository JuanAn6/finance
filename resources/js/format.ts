const currency = new Intl.NumberFormat('es-ES', { style: 'currency', currency: 'EUR', useGrouping: 'always' });

export function formatMoney(amount: string) {
    return currency.format(Number(amount));
}

/** Expects a calendar date such as `2026-12-01`. */
export function formatDate(date: string) {
    return date.slice(0, 10).split('-').reverse().join('/');
}
