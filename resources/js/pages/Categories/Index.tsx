import { useState } from 'react';
import DeleteDialog from '../../components/DeleteDialog';
import FormDialog from '../../components/FormDialog';
import SelectField from '../../components/SelectField';
import TextField from '../../components/TextField';
import { formatMoney } from '../../format';
import AppLayout from '../../layouts/AppLayout';

interface Category {
    id: number;
    name: string;
    kind: 'expense' | 'income' | 'transfer';
    color: string;
    monthly_limit: string | null;
}

const kinds = [
    { value: 'expense', label: 'Gasto', title: 'Gastos' },
    { value: 'income', label: 'Ingreso', title: 'Ingresos' },
    { value: 'transfer', label: 'Traspaso', title: 'Traspasos' },
];

export default function Index({ categories }: { categories: Category[] }) {
    return (
        <AppLayout>
            <div className="flex items-center justify-between gap-4">
                <h1 className="text-2xl font-semibold tracking-tight">Categorías</h1>
                <FormDialog trigger="Nueva categoría" title="Nueva categoría" action="/categories" method="post">
                    {(errors) => <Fields errors={errors} />}
                </FormDialog>
            </div>

            {kinds.map(({ value, title }) => {
                const group = categories.filter((category) => category.kind === value);

                return (
                    <section key={value} className="mt-8">
                        <h2 className="font-semibold">{title}</h2>
                        {value === 'transfer' && (
                            <p className="mt-1 text-sm text-slate-600">
                                Dinero que mueves entre tus cuentas. No cuenta como gasto ni como ingreso.
                            </p>
                        )}
                        {group.length === 0 ? (
                            <p className="mt-3 text-sm text-slate-600">Ninguna todavía.</p>
                        ) : (
                            <ul className="mt-3 divide-y divide-slate-200 rounded-xl border border-slate-200">
                                {group.map((category) => (
                                    <li key={category.id} className="flex items-center gap-1 py-1.5 pr-2 pl-4">
                                        <span
                                            className="mr-2 size-3 shrink-0 rounded-full"
                                            style={{ backgroundColor: category.color }}
                                        />
                                        <span className="min-w-0 grow truncate">{category.name}</span>
                                        {category.kind === 'expense' && category.monthly_limit && (
                                            <span className="text-sm whitespace-nowrap text-slate-600 tabular-nums">
                                                {formatMoney(category.monthly_limit)} al mes
                                            </span>
                                        )}
                                        <FormDialog
                                            trigger="Editar"
                                            triggerLabel={`Editar ${category.name}`}
                                            triggerVariant="ghost"
                                            title="Editar categoría"
                                            action={`/categories/${category.id}`}
                                            method="put"
                                        >
                                            {(errors) => <Fields errors={errors} category={category} />}
                                        </FormDialog>
                                        <DeleteDialog
                                            name={category.name}
                                            action={`/categories/${category.id}`}
                                            description="Sus movimientos se quedarán sin categoría y se borrarán sus reglas. No se puede deshacer."
                                        />
                                    </li>
                                ))}
                            </ul>
                        )}
                    </section>
                );
            })}
        </AppLayout>
    );
}

function Fields({ errors, category }: { errors: Record<string, string>; category?: Category }) {
    const [kind, setKind] = useState<string>(category?.kind ?? 'expense');

    return (
        <>
            <TextField
                label="Nombre"
                name="name"
                defaultValue={category?.name}
                error={errors.name}
                maxLength={100}
                required
            />
            <SelectField label="Tipo" name="kind" items={kinds} value={kind} onChange={setKind} error={errors.kind} />
            {kind === 'expense' && (
                <TextField
                    label="Límite mensual en euros (opcional)"
                    name="monthly_limit"
                    type="number"
                    inputMode="decimal"
                    min={1}
                    step="0.01"
                    defaultValue={category?.monthly_limit ?? ''}
                    error={errors.monthly_limit}
                />
            )}
            <TextField
                label="Color"
                name="color"
                type="color"
                defaultValue={category?.color ?? '#2563eb'}
                error={errors.color}
            />
        </>
    );
}
