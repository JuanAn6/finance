import { Form, Link, router } from '@inertiajs/react';
import { useState, type SubmitEvent } from 'react';
import Button, { buttonClass } from '../../components/Button';
import Checkbox from '../../components/Checkbox';
import DeleteDialog from '../../components/DeleteDialog';
import FormDialog from '../../components/FormDialog';
import RuleFields from '../../components/RuleFields';
import SelectField from '../../components/SelectField';
import TextField from '../../components/TextField';
import { formatDate, formatMoney, today } from '../../format';
import AppLayout from '../../layouts/AppLayout';

interface Option {
    id: number;
    name: string;
}

interface Transaction {
    id: number;
    booked_on: string;
    description: string;
    amount: string;
    notes: string | null;
    imported_as: { description: string } | null;
    account: Option;
    category: (Option & { color: string }) | null;
}

interface Props {
    transactions: {
        data: Transaction[];
        total: number;
        current_page: number;
        last_page: number;
        prev_page_url: string | null;
        next_page_url: string | null;
    };
    accounts: Option[];
    categories: Option[];
    filters: {
        search: string | null;
        account: number | null;
        category: string | null;
        from: string | null;
        to: string | null;
    };
}

function toItems(options: Option[]) {
    return options.map(({ id, name }) => ({ value: String(id), label: name }));
}

const UNCHOSEN = 'unchosen';

function toUrl(filters: [string, unknown][]) {
    const filled = filters.filter(([, value]) => value !== '' && value !== null);

    return `/transactions?${new URLSearchParams(filled.map(([name, value]) => [name, String(value)]))}`;
}

function filter(event: SubmitEvent<HTMLFormElement>) {
    event.preventDefault();

    router.get(toUrl([...new FormData(event.currentTarget)]));
}

export default function Index({ transactions, accounts, categories, filters }: Props) {
    const [selected, setSelected] = useState<number[]>([]);
    const [showFilters, setShowFilters] = useState(false);
    const [bulkCategory, setBulkCategory] = useState(UNCHOSEN);
    const visible = transactions.data.map(({ id }) => id);
    const chosen = visible.filter((id) => selected.includes(id));
    const isFiltered = Object.values(filters).some((value) => value !== null);
    const categoryItems = [{ value: '', label: 'Sin categoría' }, ...toItems(categories)];

    return (
        <AppLayout>
            <div className="flex items-center justify-between gap-4">
                <h1 className="text-2xl font-semibold tracking-tight">Movimientos</h1>
                {accounts.length > 0 && (
                    <FormDialog
                        trigger="Nuevo movimiento"
                        title="Nuevo movimiento"
                        action="/transactions"
                        method="post"
                    >
                        {(errors) => (
                            <Fields
                                errors={errors}
                                accounts={accounts}
                                accountId={filters.account ?? accounts[0].id}
                                categoryItems={[{ value: '', label: 'Según mis reglas' }, ...toItems(categories)]}
                            />
                        )}
                    </FormDialog>
                )}
            </div>

            <Button
                variant="secondary"
                className="mt-6 sm:hidden"
                aria-expanded={showFilters}
                onClick={() => setShowFilters(!showFilters)}
            >
                {isFiltered ? 'Filtros activos' : 'Filtros'}
            </Button>

            <form
                key={JSON.stringify(filters)}
                onSubmit={filter}
                className={`${showFilters ? 'grid' : 'hidden sm:grid'} mt-4 grid-cols-1 items-end gap-4 sm:mt-6 sm:grid-cols-2 lg:grid-cols-5`}
            >
                <TextField
                    label="Buscar"
                    name="search"
                    type="search"
                    defaultValue={filters.search ?? ''}
                    maxLength={100}
                />
                <SelectField
                    label="Cuenta"
                    name="account"
                    items={[{ value: '', label: 'Todas' }, ...toItems(accounts)]}
                    defaultValue={String(filters.account ?? '')}
                />
                <SelectField
                    label="Categoría"
                    name="category"
                    items={[
                        { value: '', label: 'Todas' },
                        { value: 'none', label: 'Sin categoría' },
                        ...toItems(categories),
                    ]}
                    defaultValue={filters.category ?? ''}
                />
                <TextField label="Desde" name="from" type="date" defaultValue={filters.from ?? ''} />
                <TextField label="Hasta" name="to" type="date" defaultValue={filters.to ?? ''} />
                <div className="flex gap-2 sm:col-span-full">
                    <Button type="submit">Filtrar</Button>
                    {isFiltered && (
                        <Link href="/transactions" className={buttonClass('ghost')}>
                            Quitar filtros
                        </Link>
                    )}
                </div>
            </form>

            {transactions.data.length === 0 ? (
                <p className="mt-8 text-slate-600">
                    {transactions.total > 0 ? (
                        <>
                            En esta página ya no quedan movimientos.{' '}
                            <Link
                                href={toUrl(Object.entries(filters))}
                                className="font-medium text-slate-900 underline underline-offset-4"
                            >
                                Volver a la primera
                            </Link>
                            .
                        </>
                    ) : isFiltered ? (
                        'Ningún movimiento coincide con los filtros.'
                    ) : (
                        <>
                            Todavía no hay movimientos.{' '}
                            <Link href="/imports" className="font-medium text-slate-900 underline underline-offset-4">
                                Importa un CSV
                            </Link>{' '}
                            {accounts.length > 0 ? (
                                'o añádelos a mano.'
                            ) : (
                                <>
                                    o{' '}
                                    <Link
                                        href="/accounts"
                                        className="font-medium text-slate-900 underline underline-offset-4"
                                    >
                                        crea una cuenta
                                    </Link>{' '}
                                    para añadirlos a mano.
                                </>
                            )}
                        </>
                    )}
                </p>
            ) : (
                <>
                    <div className="mt-8 flex items-center justify-between gap-4 pl-4 text-sm">
                        <label className="flex items-center gap-3">
                            <Checkbox
                                checked={chosen.length === visible.length}
                                onCheckedChange={(checked) => setSelected(checked ? visible : [])}
                            />
                            Seleccionar esta página
                        </label>
                        <p className="text-slate-600">
                            {transactions.total === 1 ? '1 movimiento' : `${transactions.total} movimientos`}
                        </p>
                    </div>

                    <ul className="mt-3 divide-y divide-slate-200 rounded-xl border border-slate-200">
                        {transactions.data.map((transaction) => (
                            <li key={transaction.id} className="flex items-center gap-3 py-3 pr-2 pl-4">
                                <Checkbox
                                    aria-label={`Seleccionar ${transaction.description}`}
                                    checked={selected.includes(transaction.id)}
                                    onCheckedChange={(checked) =>
                                        setSelected(
                                            checked
                                                ? [...selected, transaction.id]
                                                : selected.filter((id) => id !== transaction.id),
                                        )
                                    }
                                />
                                <Details transaction={transaction} />
                                <div className="flex shrink-0 flex-col sm:flex-row">
                                    <FormDialog
                                        trigger="Editar"
                                        triggerLabel={`Editar ${transaction.description}`}
                                        triggerVariant="ghost"
                                        title="Editar movimiento"
                                        action={`/transactions/${transaction.id}`}
                                        method="put"
                                    >
                                        {(errors) => (
                                            <Fields
                                                errors={errors}
                                                accounts={accounts}
                                                accountId={transaction.account.id}
                                                categoryItems={categoryItems}
                                                transaction={transaction}
                                            />
                                        )}
                                    </FormDialog>
                                    <FormDialog
                                        trigger="Regla"
                                        triggerLabel={`Crear regla con ${transaction.description}`}
                                        triggerVariant="ghost"
                                        title="Nueva regla"
                                        action="/category-rules"
                                        method="post"
                                    >
                                        {(errors) => (
                                            <RuleFields
                                                errors={errors}
                                                categories={categories}
                                                pattern={transaction.description}
                                                categoryId={transaction.category?.id}
                                            />
                                        )}
                                    </FormDialog>
                                    <DeleteDialog
                                        name={transaction.description}
                                        action={`/transactions/${transaction.id}`}
                                        description={
                                            transaction.imported_as
                                                ? 'No se puede deshacer. Si vuelves a importar su documento, aparecerá como nuevo.'
                                                : 'No se puede deshacer.'
                                        }
                                    />
                                </div>
                            </li>
                        ))}
                    </ul>

                    {chosen.length > 0 && (
                        <Form
                            action="/transactions/categorize"
                            method="post"
                            transform={() => ({ category_id: bulkCategory, transaction_ids: chosen })}
                            options={{ preserveScroll: true }}
                            onSuccess={() => {
                                setSelected([]);
                                setBulkCategory(UNCHOSEN);
                            }}
                            className="sticky bottom-4 mt-4 flex flex-wrap items-end gap-3 rounded-xl border border-slate-200 bg-white p-4 shadow-lg"
                        >
                            {({ errors, processing }) => (
                                <>
                                    <div className="min-w-0 grow sm:max-w-xs">
                                        <SelectField
                                            label={
                                                chosen.length === 1
                                                    ? 'Categoría para 1 movimiento'
                                                    : `Categoría para ${chosen.length} movimientos`
                                            }
                                            name="category_id"
                                            items={[{ value: UNCHOSEN, label: 'Elige una' }, ...categoryItems]}
                                            value={bulkCategory}
                                            onChange={setBulkCategory}
                                            error={errors.category_id ?? errors.transaction_ids}
                                        />
                                    </div>
                                    <Button type="submit" disabled={processing || bulkCategory === UNCHOSEN}>
                                        Guardar
                                    </Button>
                                </>
                            )}
                        </Form>
                    )}

                    {transactions.last_page > 1 && (
                        <nav aria-label="Páginas" className="mt-6 flex items-center justify-between gap-4 text-sm">
                            <PageLink href={transactions.prev_page_url} label="Anterior" />
                            <span className="text-slate-600">
                                Página {transactions.current_page} de {transactions.last_page}
                            </span>
                            <PageLink href={transactions.next_page_url} label="Siguiente" />
                        </nav>
                    )}
                </>
            )}
        </AppLayout>
    );
}

interface FieldsProps {
    errors: Record<string, string>;
    accounts: Option[];
    accountId: number;
    categoryItems: { value: string; label: string }[];
    transaction?: Transaction;
}

function Fields({ errors, accounts, accountId, categoryItems, transaction }: FieldsProps) {
    return (
        <>
            <TextField
                label="Concepto"
                name="description"
                defaultValue={transaction?.description}
                error={errors.description}
                maxLength={500}
                required
            />
            {transaction?.imported_as && transaction.imported_as.description !== transaction.description && (
                <p className="-mt-2 text-sm break-words text-slate-600">
                    En el banco: {transaction.imported_as.description}
                </p>
            )}
            <SelectField
                label="Tipo"
                name="direction"
                items={[
                    { value: 'out', label: 'Gasto' },
                    { value: 'in', label: 'Ingreso o devolución' },
                ]}
                defaultValue={transaction && Number(transaction.amount) >= 0 ? 'in' : 'out'}
                error={errors.direction}
            />
            <TextField
                label="Importe en euros"
                name="amount"
                type="number"
                inputMode="decimal"
                min={0}
                step="0.01"
                defaultValue={transaction?.amount.replace('-', '')}
                error={errors.amount}
                required
            />
            <TextField
                label="Fecha"
                name="booked_on"
                type="date"
                min="1900-01-01"
                max="2999-12-31"
                defaultValue={transaction?.booked_on ?? today()}
                error={errors.booked_on}
                required
            />
            <SelectField
                label="Cuenta"
                name="account_id"
                items={toItems(accounts)}
                defaultValue={String(accountId)}
                error={errors.account_id}
            />
            <SelectField
                label="Categoría"
                name="category_id"
                items={categoryItems}
                defaultValue={String(transaction?.category?.id ?? '')}
                error={errors.category_id}
            />
            <TextField
                label="Nota (opcional)"
                name="notes"
                defaultValue={transaction?.notes ?? ''}
                error={errors.notes}
                maxLength={255}
            />
        </>
    );
}

function Details({ transaction }: { transaction: Transaction }) {
    const { category } = transaction;

    return (
        <div className="flex min-w-0 grow flex-col gap-x-4 sm:flex-row sm:items-center">
            <div className="min-w-0 grow">
                <p className="line-clamp-2 font-medium break-words">{transaction.description}</p>
                <p className="flex flex-wrap items-center gap-x-2 text-sm text-slate-600">
                    <span className="tabular-nums">{formatDate(transaction.booked_on)}</span>
                    <span>{transaction.account.name}</span>
                    {category ? (
                        <span className="flex items-center gap-1.5">
                            <span className="size-2.5 rounded-full" style={{ backgroundColor: category.color }} />
                            {category.name}
                        </span>
                    ) : (
                        <span className="text-amber-800">Sin categoría</span>
                    )}
                </p>
                {transaction.notes && <p className="text-sm break-words text-slate-600">{transaction.notes}</p>}
            </div>
            <p className="font-medium whitespace-nowrap tabular-nums">{formatMoney(transaction.amount)}</p>
        </div>
    );
}

function PageLink({ href, label }: { href: string | null; label: string }) {
    return href ? (
        <Link href={href} className={buttonClass('secondary')}>
            {label}
        </Link>
    ) : (
        <span className={`${buttonClass('secondary')} invisible`}>{label}</span>
    );
}
