import { Tooltip } from '@base-ui/react/tooltip';
import { formatMoney, formatMonth } from '../format';

export interface Figures {
    income: string;
    expenses: string;
    savings: string;
}

export type Month = Figures & { month: string };

const series = [
    { key: 'income', label: 'Ingresos', color: '#257de0' },
    { key: 'expenses', label: 'Gastos', color: '#f47230' },
] as const;

const wholeNumber = new Intl.NumberFormat('es-ES', { useGrouping: 'always', maximumFractionDigits: 0 });

/** Round steps (1, 2 or 5 times a power of ten) that cover the highest value in at most five. */
function getTicks(highest: number) {
    const power = 10 ** Math.floor(Math.log10(Math.max(highest, 10) / 5));
    const step = [1, 2, 5, 10].map((factor) => factor * power).find((value) => value * 5 >= highest) ?? power;
    const count = Math.max(1, Math.ceil(highest / step));

    return Array.from({ length: count + 1 }, (_, index) => index * step);
}

export default function MonthsChart({ months }: { months: Month[] }) {
    const ticks = getTicks(Math.max(...months.flatMap(({ income, expenses }) => [Number(income), Number(expenses)])));
    const top = ticks[ticks.length - 1];

    return (
        <div>
            <ul className="flex gap-4 text-sm text-slate-600">
                {series.map(({ key, label, color }) => (
                    <li key={key} className="flex items-center gap-1.5">
                        <span className="size-2.5 rounded-xs" style={{ backgroundColor: color }} />
                        {label}
                    </li>
                ))}
            </ul>

            <div className="mt-4 flex gap-2 text-xs text-slate-600">
                <div aria-hidden className="relative h-48 w-11 shrink-0 text-right tabular-nums">
                    {ticks.map((tick) => (
                        <span
                            key={tick}
                            className="absolute right-0 translate-y-1/2"
                            style={{ bottom: `${(tick / top) * 100}%` }}
                        >
                            {wholeNumber.format(tick)}
                        </span>
                    ))}
                </div>
                <div className="relative min-w-0 grow">
                    <div aria-hidden className="absolute inset-x-0 top-0 h-48">
                        {ticks.map((tick) => (
                            <span
                                key={tick}
                                className="absolute inset-x-0 border-b border-slate-200"
                                style={{ bottom: `${(tick / top) * 100}%` }}
                            />
                        ))}
                    </div>
                    <Tooltip.Provider delay={0}>
                        <div className="relative flex">
                            {months.map((month) => (
                                <Tooltip.Root key={month.month}>
                                    <Tooltip.Trigger
                                        aria-label={`${formatMonth(month.month, 'long')}: ingresos ${formatMoney(month.income)}, gastos ${formatMoney(month.expenses)}`}
                                        className="min-w-0 flex-1 cursor-default rounded hover:bg-slate-900/5 focus-visible:outline-2 focus-visible:outline-slate-900"
                                    >
                                        <span className="flex h-48 items-end justify-center gap-0.5 px-0.5">
                                            {series.map(({ key, color }) => (
                                                <span
                                                    key={key}
                                                    className="max-w-6 min-w-0 flex-1 rounded-t"
                                                    style={{
                                                        height: `${(Math.max(0, Number(month[key])) / top) * 100}%`,
                                                        backgroundColor: color,
                                                    }}
                                                />
                                            ))}
                                        </span>
                                        <span className="block pt-2 pb-1">{formatMonth(month.month, 'short')}</span>
                                    </Tooltip.Trigger>
                                    <Tooltip.Portal>
                                        <Tooltip.Positioner className="z-10" sideOffset={4}>
                                            <Tooltip.Popup className="rounded-lg border border-slate-200 bg-white px-3 py-2 text-sm text-slate-900 shadow-lg">
                                                <p className="text-slate-600">{formatMonth(month.month, 'long')}</p>
                                                {series.map(({ key, label, color }) => (
                                                    <p key={key} className="mt-1 flex items-center gap-2">
                                                        <span
                                                            className="h-0.5 w-3 rounded-full"
                                                            style={{ backgroundColor: color }}
                                                        />
                                                        <span className="font-semibold">{formatMoney(month[key])}</span>
                                                        <span className="text-slate-600">{label}</span>
                                                    </p>
                                                ))}
                                            </Tooltip.Popup>
                                        </Tooltip.Positioner>
                                    </Tooltip.Portal>
                                </Tooltip.Root>
                            ))}
                        </div>
                    </Tooltip.Provider>
                </div>
            </div>

            <details className="mt-4 text-sm">
                <summary className="w-fit cursor-pointer rounded text-slate-600 hover:text-slate-900 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-slate-900">
                    Ver como tabla
                </summary>
                <div className="mt-3 overflow-x-auto">
                    <table className="w-full text-right tabular-nums">
                        <thead className="text-slate-600">
                            <tr className="border-b border-slate-200">
                                <th className="py-2 pr-4 text-left font-medium">Mes</th>
                                <th className="py-2 pr-4 font-medium">Ingresos</th>
                                <th className="py-2 pr-4 font-medium">Gastos</th>
                                <th className="py-2 font-medium">Ahorro</th>
                            </tr>
                        </thead>
                        <tbody className="divide-y divide-slate-200">
                            {months.map((month) => (
                                <tr key={month.month}>
                                    <th className="py-2 pr-4 text-left font-normal whitespace-nowrap">
                                        {formatMonth(month.month, 'short')} {month.month.slice(0, 4)}
                                    </th>
                                    <td className="py-2 pr-4 whitespace-nowrap">{formatMoney(month.income)}</td>
                                    <td className="py-2 pr-4 whitespace-nowrap">{formatMoney(month.expenses)}</td>
                                    <td className="py-2 whitespace-nowrap">{formatMoney(month.savings)}</td>
                                </tr>
                            ))}
                        </tbody>
                    </table>
                </div>
            </details>
        </div>
    );
}
