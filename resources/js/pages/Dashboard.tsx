import { Meter } from '@base-ui/react/meter';
import { Link, router } from '@inertiajs/react';
import { useState, type SubmitEvent } from 'react';
import Button from '../components/Button';
import MonthsChart, { type Figures, type Month } from '../components/MonthsChart';
import SelectField from '../components/SelectField';
import TextField from '../components/TextField';
import { formatDate, formatMoney, formatMonth } from '../format';
import AppLayout from '../layouts/AppLayout';

interface Category {
    id: number | null;
    name: string | null;
    color: string | null;
    amount: string;
}

interface CategoryLimit {
    id: number;
    name: string;
    color: string;
    monthly_limit: string;
    spent: string;
}

interface Props {
    period: { name: string; from: string; to: string; previous_from: string; previous_to: string };
    account: number | null;
    accounts: { id: number; name: string }[];
    summary: {
        figures: Figures;
        previous: Figures | null;
        categories: Category[];
        months: Month[];
        limits: CategoryLimit[];
        transactions: number;
        uncategorized: number;
    };
    largestExpenses: {
        id: number;
        booked_on: string;
        description: string;
        amount: string;
        category: { name: string } | null;
    }[];
    hasTransactions: boolean;
}

const CUSTOM = 'custom';

const periods = [
    { value: 'this_month', label: 'Este mes' },
    { value: 'previous_month', label: 'Mes anterior' },
    { value: 'last_three_months', label: 'Últimos 3 meses' },
    { value: 'this_year', label: 'Este año' },
    { value: CUSTOM, label: 'A medida' },
];

export default function Dashboard(props: Props) {
    if (!props.hasTransactions) {
        return (
            <AppLayout>
                <h1 className="text-2xl font-semibold tracking-tight">Resumen</h1>
                <p className="mt-3 text-slate-600">
                    Todavía no hay movimientos.{' '}
                    <Link href="/imports" className="font-medium text-slate-900 underline underline-offset-4">
                        Importa un CSV
                    </Link>{' '}
                    o{' '}
                    <Link href="/transactions" className="font-medium text-slate-900 underline underline-offset-4">
                        añádelos a mano
                    </Link>
                    .
                </p>
            </AppLayout>
        );
    }

    const { period, account, summary, largestExpenses } = props;
    const { figures, previous, categories, months, limits, transactions, uncategorized } = summary;

    function transactionsUrl(category: string) {
        const query = new URLSearchParams({ category, from: period.from, to: period.to });

        if (account !== null) {
            query.set('account', String(account));
        }

        return `/transactions?${query}`;
    }

    return (
        <AppLayout>
            <h1 className="text-2xl font-semibold tracking-tight">Resumen</h1>

            <Filters key={JSON.stringify([period, account])} {...props} />

            <p className="mt-6 text-sm text-slate-600">
                Del {formatDate(period.from)} al {formatDate(period.to)}
                {transactions > 0 &&
                    previous &&
                    `, comparado con del ${formatDate(period.previous_from)} al ${formatDate(period.previous_to)}`}
            </p>

            {transactions === 0 ? (
                <p className="mt-3 text-slate-600">No hay movimientos en este periodo.</p>
            ) : (
                <>
                    <dl className="mt-3 grid grid-cols-1 gap-4 sm:grid-cols-3">
                        <Tile label="Ingresos" value={figures.income} previous={previous?.income} />
                        <Tile label="Gastos" value={figures.expenses} previous={previous?.expenses} />
                        <Tile label="Ahorro" value={figures.savings} previous={previous?.savings} />
                    </dl>

                    {uncategorized > 0 && (
                        <p className="mt-4 rounded-lg bg-amber-50 px-4 py-3 text-sm text-amber-900">
                            {uncategorized === 1
                                ? 'Hay 1 movimiento sin categoría.'
                                : `Hay ${uncategorized} movimientos sin categoría.`}{' '}
                            <Link href={transactionsUrl('none')} className="font-medium underline underline-offset-4">
                                Categorizar
                            </Link>
                        </p>
                    )}
                </>
            )}

            <section className="mt-10">
                <h2 className="font-semibold">Límites de {formatMonth(period.to, 'long')}</h2>
                <Limits limits={limits} />
            </section>

            {transactions > 0 && (
                <div className="mt-10 grid grid-cols-1 gap-10 lg:grid-cols-2">
                    <section>
                        <h2 className="font-semibold">En qué se ha ido</h2>
                        <CategoryBars categories={categories} getUrl={transactionsUrl} />
                    </section>
                    <section>
                        <h2 className="font-semibold">Mayores gastos</h2>
                        {largestExpenses.length === 0 ? (
                            <p className="mt-3 text-sm text-slate-600">No hay gastos en este periodo.</p>
                        ) : (
                            <ul className="mt-3 divide-y divide-slate-200 rounded-xl border border-slate-200">
                                {largestExpenses.map((expense) => (
                                    <li key={expense.id} className="flex items-center gap-4 px-4 py-3">
                                        <div className="min-w-0 grow">
                                            <p className="line-clamp-2 font-medium break-words">
                                                {expense.description}
                                            </p>
                                            <p className="text-sm text-slate-600">
                                                {formatDate(expense.booked_on)} ·{' '}
                                                {expense.category?.name ?? 'Sin categoría'}
                                            </p>
                                        </div>
                                        <p className="font-medium whitespace-nowrap tabular-nums">
                                            {formatMoney(expense.amount)}
                                        </p>
                                    </li>
                                ))}
                            </ul>
                        )}
                    </section>
                </div>
            )}

            <section className="mt-10">
                <h2 className="font-semibold">Evolución</h2>
                <p className="mt-1 mb-4 text-sm text-slate-600">
                    Los 12 meses hasta {formatMonth(period.to, 'long')}. Los traspasos no cuentan.
                </p>
                <MonthsChart months={months} />
            </section>
        </AppLayout>
    );
}

function Filters({ period, account, accounts }: Props) {
    const [name, setName] = useState(period.name);
    const accountQuery = account === null ? {} : { account };

    function choosePeriod(next: string) {
        setName(next);

        if (next !== CUSTOM) {
            router.get('/', { period: next, ...accountQuery });
        }
    }

    function chooseAccount(next: string) {
        const range = period.name === CUSTOM ? { from: period.from, to: period.to } : {};

        router.get('/', { period: period.name, ...range, ...(next === '' ? {} : { account: next }) });
    }

    function applyRange(event: SubmitEvent<HTMLFormElement>) {
        event.preventDefault();

        const data = new FormData(event.currentTarget);

        router.get('/', { period: CUSTOM, from: data.get('from'), to: data.get('to'), ...accountQuery });
    }

    return (
        <div className="mt-6 grid grid-cols-2 items-end gap-4 sm:flex sm:flex-wrap">
            <div className="min-w-0 sm:w-48">
                <SelectField label="Periodo" name="period" items={periods} value={name} onChange={choosePeriod} />
            </div>
            <div className="min-w-0 sm:w-48">
                <SelectField
                    label="Cuenta"
                    name="account"
                    items={[
                        { value: '', label: 'Todas' },
                        ...accounts.map((item) => ({ value: String(item.id), label: item.name })),
                    ]}
                    value={String(account ?? '')}
                    onChange={chooseAccount}
                />
            </div>
            {name === CUSTOM && (
                <form onSubmit={applyRange} className="col-span-2 grid grid-cols-2 items-end gap-4 sm:flex">
                    <TextField label="Desde" name="from" type="date" defaultValue={period.from} required />
                    <TextField label="Hasta" name="to" type="date" defaultValue={period.to} required />
                    <Button type="submit">Aplicar</Button>
                </form>
            )}
        </div>
    );
}

function Tile({ label, value, previous }: { label: string; value: string; previous?: string }) {
    const difference = Number(value) - Number(previous);

    return (
        <div className="rounded-xl border border-slate-200 p-4">
            <dt className="text-sm text-slate-600">{label}</dt>
            <dd className="mt-1 text-2xl font-semibold tracking-tight">{formatMoney(value)}</dd>
            <dd className="mt-1 text-sm text-slate-600">
                {previous === undefined
                    ? 'Sin datos anteriores'
                    : difference === 0
                      ? 'Igual que antes'
                      : `${formatMoney(String(Math.abs(difference)))} ${difference > 0 ? 'más' : 'menos'} que antes`}
            </dd>
        </div>
    );
}

function Limits({ limits }: { limits: CategoryLimit[] }) {
    const categoriesLink = (label: string) => (
        <Link href="/categories" className="font-medium text-slate-900 underline underline-offset-4">
            {label}
        </Link>
    );

    if (limits.length === 0) {
        return (
            <p className="mt-1 text-sm text-slate-600">
                Ninguna categoría tiene límite mensual. {categoriesLink('Poner límites')}
            </p>
        );
    }

    return (
        <>
            <p className="mt-1 text-sm text-slate-600">
                Cuenta el mes entero y todas tus cuentas. {categoriesLink('Cambiar límites')}
            </p>
            <ul className="mt-4 grid grid-cols-1 gap-x-10 gap-y-5 lg:grid-cols-2">
                {limits.map((category) => {
                    const spent = Math.max(0, Number(category.spent));
                    const limit = Number(category.monthly_limit);
                    const left = limit - Number(category.spent);
                    const status =
                        left < 0 ? `${formatMoney(String(-left))} por encima` : `Quedan ${formatMoney(String(left))}`;
                    const amounts = `${formatMoney(category.spent)} de ${formatMoney(category.monthly_limit)}`;

                    return (
                        <li key={category.id}>
                            <Meter.Root
                                value={Math.min(spent, limit)}
                                max={limit}
                                aria-valuetext={`${amounts}. ${status}`}
                            >
                                <div className="flex items-baseline gap-3 text-sm">
                                    <Meter.Label className="min-w-0 grow truncate font-medium">
                                        {category.name}
                                    </Meter.Label>
                                    <span
                                        className={`font-medium whitespace-nowrap tabular-nums ${left < 0 ? 'text-red-700' : ''}`}
                                    >
                                        {status}
                                    </span>
                                </div>
                                <Meter.Track
                                    className={`mt-1.5 h-2 overflow-hidden rounded-full ${left < 0 ? 'bg-red-100' : 'bg-slate-200'}`}
                                >
                                    <Meter.Indicator
                                        className={`rounded-full ${left < 0 ? 'bg-red-700' : 'bg-slate-700'}`}
                                    />
                                </Meter.Track>
                                <p className="mt-1 text-sm text-slate-600 tabular-nums">{amounts}</p>
                            </Meter.Root>
                        </li>
                    );
                })}
            </ul>
        </>
    );
}

function CategoryBars({ categories, getUrl }: { categories: Category[]; getUrl: (category: string) => string }) {
    const spent = categories.map(({ amount }) => Math.max(0, Number(amount)));
    const total = spent.reduce((sum, amount) => sum + amount, 0);
    const highest = Math.max(...spent, 0);

    if (categories.length === 0) {
        return <p className="mt-3 text-sm text-slate-600">No hay gastos en este periodo.</p>;
    }

    return (
        <ul className="mt-2 -mx-2">
            {categories.map((category, index) => (
                <li key={category.id ?? 'none'}>
                    <Link
                        href={getUrl(String(category.id ?? 'none'))}
                        className="block rounded-lg p-2 hover:bg-slate-100 focus-visible:outline-2 focus-visible:outline-slate-900"
                    >
                        <span className="flex items-baseline gap-3 text-sm">
                            <span className="min-w-0 grow truncate font-medium">
                                {category.name ?? 'Sin categoría'}
                            </span>
                            <span className="text-slate-600 tabular-nums">
                                {total > 0 && `${Math.round((spent[index] / total) * 100)} %`}
                            </span>
                            <span className="w-24 text-right font-medium whitespace-nowrap tabular-nums">
                                {formatMoney(category.amount)}
                            </span>
                        </span>
                        <span className="mt-1.5 block h-2">
                            <span
                                className="block h-full rounded-r bg-[#f47230]"
                                style={{ width: highest > 0 ? `${(spent[index] / highest) * 100}%` : 0 }}
                            />
                        </span>
                    </Link>
                </li>
            ))}
        </ul>
    );
}
