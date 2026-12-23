import { Form, Link } from '@inertiajs/react';
import Button, { buttonClass } from '../../components/Button';
import DeleteDialog from '../../components/DeleteDialog';
import SelectField from '../../components/SelectField';
import TextField from '../../components/TextField';
import { formatDate } from '../../format';
import AppLayout from '../../layouts/AppLayout';

interface Account {
    id: number;
    name: string;
}

interface Import {
    id: number;
    filename: string;
    transactions_count: number;
    completed_at: string | null;
    account: Account;
}

export default function Index({ accounts, imports }: { accounts: Account[]; imports: Import[] }) {
    return (
        <AppLayout>
            <h1 className="text-2xl font-semibold tracking-tight">Importar</h1>

            {accounts.length === 0 ? (
                <p className="mt-6 text-slate-600">
                    Primero{' '}
                    <Link href="/accounts" className="font-medium text-slate-900 underline underline-offset-4">
                        crea la cuenta
                    </Link>{' '}
                    a la que pertenecen los movimientos.
                </p>
            ) : (
                <Form action="/imports" method="post" className="mt-6 flex max-w-sm flex-col gap-4">
                    {({ errors, processing }) => (
                        <>
                            <SelectField
                                label="Cuenta"
                                name="account_id"
                                items={accounts.map(({ id, name }) => ({ value: String(id), label: name }))}
                                defaultValue={String(accounts[0].id)}
                                error={errors.account_id}
                            />
                            <TextField
                                label="Fichero CSV"
                                name="file"
                                type="file"
                                accept=".csv,.tsv,.txt"
                                error={errors.file}
                                required
                            />
                            <Button type="submit" disabled={processing} className="self-start">
                                Revisar movimientos
                            </Button>
                        </>
                    )}
                </Form>
            )}

            {imports.length > 0 && (
                <section className="mt-10">
                    <h2 className="font-semibold">Documentos importados</h2>
                    <ul className="mt-3 divide-y divide-slate-200 rounded-xl border border-slate-200">
                        {imports.map((item) => (
                            <li key={item.id} className="flex items-center gap-1 py-3 pr-2 pl-4">
                                <div className="min-w-0 grow">
                                    <p className="truncate font-medium">{item.filename}</p>
                                    <p className="truncate text-sm text-slate-600">
                                        {item.account.name} ·{' '}
                                        {item.completed_at
                                            ? `${countMovements(item.transactions_count)} · ${formatDate(item.completed_at)}`
                                            : 'Sin terminar'}
                                    </p>
                                </div>
                                {item.completed_at ? (
                                    <DeleteDialog
                                        label="Deshacer"
                                        name={item.filename}
                                        action={`/imports/${item.id}`}
                                        description={`Se borrarán los movimientos de esta importación (${item.transactions_count}).`}
                                    />
                                ) : (
                                    <>
                                        <Link href={`/imports/${item.id}`} className={buttonClass('ghost')}>
                                            Revisar
                                        </Link>
                                        <DeleteDialog
                                            label="Descartar"
                                            name={item.filename}
                                            action={`/imports/${item.id}`}
                                            description="No se ha importado ningún movimiento de este fichero."
                                        />
                                    </>
                                )}
                            </li>
                        ))}
                    </ul>
                </section>
            )}
        </AppLayout>
    );
}

function countMovements(count: number) {
    return count === 1 ? '1 movimiento' : `${count} movimientos`;
}
